use std::{
    fs::{File, OpenOptions},
    io::{BufReader, ErrorKind, Write},
    path::{Path, PathBuf},
};

use anyhow::Context;
use sqlx::{AnyPool, any::AnyPoolOptions};
use tempfile::NamedTempFile;

use crate::{
    Failure,
    quote::{Edit, Quote, Reference},
};

const SCHEMA: &str = "CREATE TABLE IF NOT EXISTS quotes (
    quote TEXT NOT NULL CHECK (length(trim(quote)) > 0),
    author TEXT NOT NULL CHECK (length(trim(author)) > 0),
    notes TEXT,
    date_added TEXT NOT NULL,
    category TEXT,
    PRIMARY KEY (quote, author)
)";
const FIELDS: &str = "quote, author, notes, date_added, category";

#[derive(Clone)]
pub enum Store {
    Json(PathBuf),
    Sql(AnyPool),
}

pub enum Change {
    Insert(Quote),
    Edit(Reference, Edit),
    Delete(Reference),
}

impl Store {
    pub async fn json(path: PathBuf) -> anyhow::Result<Self> {
        let validation_path = path.clone();
        tokio::task::spawn_blocking(move || read_file(&validation_path)).await??;
        Ok(Self::Json(path))
    }

    pub async fn sql(url: &str) -> anyhow::Result<Self> {
        sqlx::any::install_default_drivers();
        let pool = AnyPoolOptions::new()
            .max_connections(if url.starts_with("sqlite:") { 1 } else { 8 })
            .connect(url)
            .await?;
        sqlx::query(SCHEMA).execute(&pool).await?;
        Ok(Self::Sql(pool))
    }

    pub async fn list(&self) -> Result<Vec<Quote>, Failure> {
        match self {
            Self::Sql(pool) => Ok(sqlx::query_as(&format!(
                "SELECT {FIELDS} FROM quotes ORDER BY quote, author"
            ))
            .fetch_all(pool)
            .await?),
            Self::Json(path) => {
                let path = path.clone();
                Ok(tokio::task::spawn_blocking(move || read_file(&path))
                    .await
                    .context("join quote read")??)
            }
        }
    }

    pub async fn get(&self, (quote, author): Reference) -> Result<Quote, Failure> {
        match self {
            Self::Sql(pool) => sqlx::query_as(&format!(
                "SELECT {FIELDS} FROM quotes WHERE quote = $1 AND author = $2"
            ))
            .bind(quote)
            .bind(author)
            .fetch_optional(pool)
            .await?
            .ok_or(Failure::Missing),
            Self::Json(_) => self
                .list()
                .await?
                .into_iter()
                .find(|record| record.quote == quote && record.author == author)
                .ok_or(Failure::Missing),
        }
    }

    pub async fn change(&self, change: Change) -> Result<Option<Quote>, Failure> {
        match self {
            Self::Sql(pool) => change_sql(pool, change).await,
            Self::Json(path) => {
                let path = path.clone();
                tokio::task::spawn_blocking(move || change_file(&path, change))
                    .await
                    .context("join quote write")?
            }
        }
    }
}

async fn change_sql(pool: &AnyPool, change: Change) -> Result<Option<Quote>, Failure> {
    match change {
        Change::Insert(record) => {
            sqlx::query("INSERT INTO quotes (quote, author, notes, date_added, category) VALUES ($1, $2, $3, $4, $5)")
                .bind(&record.quote).bind(&record.author).bind(&record.notes)
                .bind(&record.date_added).bind(&record.category).execute(pool).await?;
            Ok(Some(record))
        }
        Change::Edit((quote, author), edit) => {
            let record = sqlx::query_as(&format!(
                "UPDATE quotes SET quote = COALESCE($1, quote), author = COALESCE($2, author),
                 notes = CASE WHEN $3 THEN $4 ELSE notes END,
                 category = CASE WHEN $5 THEN $6 ELSE category END
                 WHERE quote = $7 AND author = $8 RETURNING {FIELDS}"
            ))
            .bind(edit.quote.flatten())
            .bind(edit.author.flatten())
            .bind(edit.notes.is_some())
            .bind(edit.notes.flatten())
            .bind(edit.category.is_some())
            .bind(edit.category.flatten())
            .bind(quote)
            .bind(author)
            .fetch_optional(pool)
            .await?
            .ok_or(Failure::Missing)?;
            Ok(Some(record))
        }
        Change::Delete((quote, author)) => {
            let result = sqlx::query("DELETE FROM quotes WHERE quote = $1 AND author = $2")
                .bind(quote)
                .bind(author)
                .execute(pool)
                .await?;
            if result.rows_affected() == 0 {
                return Err(Failure::Missing);
            }
            Ok(None)
        }
    }
}

fn read_file(path: &Path) -> anyhow::Result<Vec<Quote>> {
    match File::open(path) {
        Ok(file) => {
            let records: Vec<Quote> = serde_json::from_reader(BufReader::new(file))?;
            let mut keys = std::collections::HashSet::new();
            for record in &records {
                anyhow::ensure!(
                    keys.insert((&record.quote, &record.author)),
                    "duplicate quote and author in JSON store"
                );
            }
            Ok(records)
        }
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(Vec::new()),
        Err(error) => Err(error.into()),
    }
}

fn change_file(path: &Path, change: Change) -> Result<Option<Quote>, Failure> {
    let lock_path = path.with_added_extension("lock");
    let lock_file = OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(lock_path)
        .context("open quote lock")?;
    lock_file.lock().context("lock quote file")?;
    let mut records = read_file(path)?;
    let result = match change {
        Change::Insert(record) => {
            records.push(record.clone());
            Some(record)
        }
        Change::Edit(reference, edit) => {
            let index = position(&records, reference)?;
            let record = &mut records[index];
            edit.apply(record);
            Some(record.clone())
        }
        Change::Delete(reference) => {
            records.remove(position(&records, reference)?);
            None
        }
    };
    if let Some(record) = &result
        && records
            .iter()
            .filter(|entry| entry.quote == record.quote && entry.author == record.author)
            .count()
            != 1
    {
        return Err(Failure::Conflict);
    }
    let parent = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let mut replacement = NamedTempFile::new_in(parent).context("create quote snapshot")?;
    serde_json::to_writer_pretty(&mut replacement, &records).context("serialize quote snapshot")?;
    replacement
        .write_all(b"\n")
        .context("finish quote snapshot")?;
    replacement
        .as_file()
        .sync_all()
        .context("flush quote snapshot")?;
    replacement
        .persist(path)
        .context("replace quote snapshot")?;
    Ok(result)
}

fn position(records: &[Quote], (quote, author): Reference) -> Result<usize, Failure> {
    records
        .iter()
        .position(|entry| entry.quote == quote && entry.author == author)
        .ok_or(Failure::Missing)
}
