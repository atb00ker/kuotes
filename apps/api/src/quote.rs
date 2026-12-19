use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use chrono::Utc;
use serde::{Deserialize, Deserializer, Serialize};

use crate::Failure;

#[derive(Clone, Debug, Deserialize, Serialize, sqlx::FromRow)]
pub struct Quote {
    pub quote: String,
    pub author: String,
    pub notes: Option<String>,
    pub date_added: String,
    pub category: Option<String>,
}

pub type Reference = (String, String);

pub fn reference(record: &Quote) -> String {
    let value = serde_json::json!([record.quote, record.author]);
    URL_SAFE_NO_PAD.encode(value.to_string())
}

pub fn parse_reference(value: &str) -> Result<Reference, Failure> {
    let bytes = URL_SAFE_NO_PAD
        .decode(value)
        .map_err(|_| Failure::Missing)?;
    serde_json::from_slice(&bytes).map_err(|_| Failure::Missing)
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Edit {
    #[serde(default, deserialize_with = "present")]
    pub quote: Option<Option<String>>,
    #[serde(default, deserialize_with = "present")]
    pub author: Option<Option<String>>,
    #[serde(default, deserialize_with = "present")]
    pub notes: Option<Option<String>>,
    #[serde(default, deserialize_with = "present")]
    pub category: Option<Option<String>>,
}

fn present<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<Option<String>>, D::Error> {
    Option::deserialize(deserializer).map(Some)
}

fn required(value: Option<String>, label: &'static str, limit: usize) -> Result<String, Failure> {
    value
        .filter(|text| !text.trim().is_empty() && !text.contains('\0') && text.len() <= limit)
        .ok_or(Failure::Invalid(label))
}

impl Edit {
    pub fn validate(&self, categories: &[String]) -> Result<(), Failure> {
        if let Some(value) = &self.quote {
            required(value.clone(), "quote must contain 1 to 2048 bytes", 2048)?;
        }
        if let Some(value) = &self.author {
            required(value.clone(), "author must contain 1 to 256 bytes", 256)?;
        }
        if self
            .notes
            .as_ref()
            .and_then(Option::as_ref)
            .is_some_and(|notes| notes.len() > 8192 || notes.contains('\0'))
        {
            return Err(Failure::Invalid("notes must contain at most 8192 bytes"));
        }
        if self
            .category
            .as_ref()
            .and_then(Option::as_ref)
            .is_some_and(|category| !categories.contains(category))
        {
            return Err(Failure::Invalid(
                "category is not one of the configured choices",
            ));
        }
        Ok(())
    }

    pub fn create(self) -> Result<Quote, Failure> {
        Ok(Quote {
            quote: self
                .quote
                .flatten()
                .ok_or(Failure::Invalid("quote is required"))?,
            author: self
                .author
                .flatten()
                .ok_or(Failure::Invalid("author is required"))?,
            notes: self.notes.flatten(),
            category: self.category.flatten(),
            date_added: Utc::now().date_naive().to_string(),
        })
    }

    pub fn apply(self, record: &mut Quote) {
        if let Some(quote) = self.quote.flatten() {
            record.quote = quote;
        }
        if let Some(author) = self.author.flatten() {
            record.author = author;
        }
        if let Some(notes) = self.notes {
            record.notes = notes;
        }
        if let Some(category) = self.category {
            record.category = category;
        }
    }
}
