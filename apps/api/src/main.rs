mod quote;

use std::{env, net::SocketAddr, path::PathBuf};

use anyhow::Context;
use axum::{
    Json, Router,
    extract::{DefaultBodyLimit, FromRequestParts, Path, State, rejection::JsonRejection},
    http::{HeaderValue, StatusCode, header, request::Parts},
    response::{IntoResponse, Response},
    routing::get,
};
use kuotes_database::{Change, Quote, Store, StoreError};
use rand::seq::IndexedRandom;
use serde_json::json;
use subtle::ConstantTimeEq;
use url::Url;

use crate::quote::{Edit, parse_reference, reference};

#[derive(Debug, thiserror::Error)]
enum Failure {
    #[error("{0}")]
    Invalid(&'static str),
    #[error("valid edit token required")]
    Unauthorized,
    #[error("quote not found")]
    Missing,
    #[error("a record with this quote and author already exists")]
    Conflict,
    #[error("quote storage unavailable")]
    Storage(#[from] anyhow::Error),
}

impl From<StoreError> for Failure {
    fn from(error: StoreError) -> Self {
        match error {
            StoreError::Missing => Self::Missing,
            StoreError::Conflict => Self::Conflict,
            StoreError::Storage(error) => Self::Storage(error),
        }
    }
}

impl IntoResponse for Failure {
    fn into_response(self) -> Response {
        let status = match &self {
            Self::Invalid(_) => StatusCode::BAD_REQUEST,
            Self::Unauthorized => StatusCode::UNAUTHORIZED,
            Self::Missing => StatusCode::NOT_FOUND,
            Self::Conflict => StatusCode::CONFLICT,
            Self::Storage(error) => {
                tracing::error!(
                    error = format!("{error:#}"),
                    "quote storage operation failed"
                );
                StatusCode::INTERNAL_SERVER_ERROR
            }
        };
        let mut response = (status, Json(json!({"error": self.to_string()}))).into_response();
        if status == StatusCode::UNAUTHORIZED {
            response
                .headers_mut()
                .insert(header::WWW_AUTHENTICATE, HeaderValue::from_static("Bearer"));
        }
        response
    }
}

#[derive(Clone)]
struct App {
    store: Store,
    edit_token: Option<String>,
    categories: Vec<String>,
    public_url: Url,
}

struct Editor;

impl FromRequestParts<App> for Editor {
    type Rejection = Failure;

    async fn from_request_parts(parts: &mut Parts, app: &App) -> Result<Self, Self::Rejection> {
        let expected = app.edit_token.as_deref().ok_or(Failure::Unauthorized)?;
        let supplied = parts
            .headers
            .get(header::AUTHORIZATION)
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.split_once(' '))
            .filter(|(scheme, _)| scheme.eq_ignore_ascii_case("Bearer"))
            .map(|(_, token)| token)
            .ok_or(Failure::Unauthorized)?;
        if bool::from(expected.as_bytes().ct_eq(supplied.as_bytes())) {
            Ok(Self)
        } else {
            Err(Failure::Unauthorized)
        }
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_writer(std::io::stderr)
        .init();
    let bind: SocketAddr = env::var("KUOTES_BIND")
        .unwrap_or_else(|_| "127.0.0.1:3000".into())
        .parse()
        .context("invalid KUOTES_BIND")?;
    let public_url =
        Url::parse(&env::var("KUOTES_PUBLIC_URL").unwrap_or_else(|_| format!("http://{bind}")))
            .context("invalid KUOTES_PUBLIC_URL")?;
    anyhow::ensure!(
        matches!(public_url.scheme(), "http" | "https")
            && public_url.host().is_some()
            && public_url.username().is_empty()
            && public_url.password().is_none()
            && public_url.path() == "/"
            && public_url.query().is_none()
            && public_url.fragment().is_none(),
        "KUOTES_PUBLIC_URL must be an HTTP or HTTPS origin"
    );
    let store = configured_store().await?;
    let categories = std::iter::once("political".to_owned())
        .chain(
            env::var("KUOTES_CATEGORIES")
                .unwrap_or_default()
                .split(',')
                .map(str::trim)
                .filter(|name| !name.is_empty())
                .map(str::to_owned),
        )
        .collect();
    let app = App {
        store,
        edit_token: env::var("KUOTES_EDIT_TOKEN")
            .ok()
            .filter(|token| !token.trim().is_empty()),
        categories,
        public_url,
    };
    let listener = tokio::net::TcpListener::bind(bind).await?;
    tracing::info!(address = %listener.local_addr()?, "Kuotes listening");
    axum::serve(listener, router(app))
        .with_graceful_shutdown(shutdown())
        .await?;
    Ok(())
}

async fn shutdown() {
    #[cfg(unix)]
    if let Ok(mut signal) =
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
    {
        tokio::select! {
            _ = tokio::signal::ctrl_c() => {},
            _ = signal.recv() => {},
        }
        return;
    }
    let _ = tokio::signal::ctrl_c().await;
}

async fn configured_store() -> anyhow::Result<Store> {
    match env::var("KUOTES_STORE").as_deref().unwrap_or("json") {
        "json" => Store::json(PathBuf::from(
            env::var_os("KUOTES_JSON_PATH").unwrap_or_else(|| "quotes.json".into()),
        ))
        .await
        .context("could not read JSON quote store"),
        "sqlite" => {
            let url = env::var("KUOTES_DATABASE_URL")
                .unwrap_or_else(|_| "sqlite://quotes.db?mode=rwc".into());
            anyhow::ensure!(
                url.starts_with("sqlite:"),
                "SQLite requires a sqlite: database URL"
            );
            Store::sql(&url)
                .await
                .map_err(|_| anyhow::anyhow!("could not initialize SQLite quote store"))
        }
        "postgres" => {
            let url = env::var("KUOTES_DATABASE_URL")
                .context("PostgreSQL requires KUOTES_DATABASE_URL")?;
            anyhow::ensure!(
                url.starts_with("postgres://") || url.starts_with("postgresql://"),
                "PostgreSQL requires a postgres: database URL"
            );
            Store::sql(&url)
                .await
                .map_err(|_| anyhow::anyhow!("could not initialize PostgreSQL quote store"))
        }
        _ => anyhow::bail!("KUOTES_STORE must be json, sqlite or postgres"),
    }
}

fn router(app: App) -> Router {
    Router::new()
        .route("/health", get(|| async { StatusCode::NO_CONTENT }))
        .route("/quotes", get(list).post(create))
        .route("/quotes/random", get(random))
        .route("/quotes/download", get(download_link))
        .route("/quotes/download.json", get(download))
        .route(
            "/quotes/{reference}",
            get(single).patch(edit).delete(remove),
        )
        .fallback(|| async { Failure::Missing })
        .layer(DefaultBodyLimit::max(32 * 1024))
        .with_state(app)
}

async fn list(State(app): State<App>) -> Result<Json<Vec<Quote>>, Failure> {
    Ok(Json(app.store.list().await?))
}

async fn random(State(app): State<App>) -> Result<Response, Failure> {
    let records = app.store.list().await?;
    let record = records.choose(&mut rand::rng()).ok_or(Failure::Missing)?;
    Ok(record_response(StatusCode::OK, record))
}

async fn single(State(app): State<App>, Path(value): Path<String>) -> Result<Response, Failure> {
    let record = app.store.get(parse_reference(&value)?).await?;
    Ok(record_response(StatusCode::OK, &record))
}

fn read_edit(
    body: Result<Json<Edit>, JsonRejection>,
    categories: &[String],
) -> Result<Edit, Failure> {
    let Json(edit) = body.map_err(|_| {
        Failure::Invalid("expected a JSON object with only quote, author, notes and category")
    })?;
    edit.validate(categories)?;
    Ok(edit)
}

async fn create(
    State(app): State<App>,
    _: Editor,
    body: Result<Json<Edit>, JsonRejection>,
) -> Result<Response, Failure> {
    let record = read_edit(body, &app.categories)?.create()?;
    app.store.change(Change::Insert(record.clone())).await?;
    Ok(record_response(StatusCode::CREATED, &record))
}

async fn edit(
    State(app): State<App>,
    _: Editor,
    Path(value): Path<String>,
    body: Result<Json<Edit>, JsonRejection>,
) -> Result<Response, Failure> {
    let edit = read_edit(body, &app.categories)?;
    let record = app
        .store
        .change(Change::Edit(parse_reference(&value)?, edit.into()))
        .await?
        .context("storage did not return edited record")?;
    Ok(record_response(StatusCode::OK, &record))
}

async fn remove(
    State(app): State<App>,
    _: Editor,
    Path(value): Path<String>,
) -> Result<Json<serde_json::Value>, Failure> {
    app.store
        .change(Change::Delete(parse_reference(&value)?))
        .await?;
    Ok(Json(json!({"deleted": true})))
}

fn record_response(status: StatusCode, record: &Quote) -> Response {
    (
        status,
        [("x-quote-reference", reference(record))],
        Json(record),
    )
        .into_response()
}

async fn download_link(State(app): State<App>) -> Json<serde_json::Value> {
    let mut url = app.public_url;
    url.set_path("/quotes/download.json");
    Json(json!({"url": url.as_str()}))
}

async fn download(State(app): State<App>) -> Result<impl IntoResponse, Failure> {
    let records = app.store.list().await?;
    Ok((
        [(
            header::CONTENT_DISPOSITION,
            "attachment; filename=\"quotes.json\"",
        )],
        Json(records),
    ))
}
