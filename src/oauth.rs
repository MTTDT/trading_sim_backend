use oauth2::{basic::BasicClient, AuthUrl, ClientId, ClientSecret, RedirectUrl, TokenUrl};
use serde::Deserialize;
use sqlx::PgPool;
use uuid::Uuid;

use crate::state::AppError;

pub const STATE_KEY: &str = "oauth_state";

pub fn internal(e: impl std::fmt::Display) -> AppError {
    AppError::Internal(e.to_string())
}

pub fn env(name: &str) -> Result<String, AppError> {
    std::env::var(name).map_err(|_| AppError::Internal(format!("missing env var {name}")))
}

pub fn frontend_url() -> String {
    std::env::var("FRONTEND_URL").unwrap_or_else(|_| "http://localhost:5173".into())
}

pub fn github_client() -> Result<
    BasicClient<
        oauth2::EndpointSet,
        oauth2::EndpointNotSet,
        oauth2::EndpointNotSet,
        oauth2::EndpointNotSet,
        oauth2::EndpointSet,
    >,
    AppError,
> {
    Ok(BasicClient::new(ClientId::new(env("GITHUB_CLIENT_ID")?))
        .set_client_secret(ClientSecret::new(env("GITHUB_CLIENT_SECRET")?))
        .set_auth_uri(
            AuthUrl::new("https://github.com/login/oauth/authorize".into()).map_err(internal)?,
        )
        .set_token_uri(
            TokenUrl::new("https://github.com/login/oauth/access_token".into()).map_err(internal)?,
        )
        .set_redirect_uri(RedirectUrl::new(env("GITHUB_REDIRECT_URL")?).map_err(internal)?))
}

#[derive(Deserialize)]
pub struct CallbackParams {
    pub code: String,
    pub state: String,
}

#[derive(Deserialize)]
pub struct GithubUser {
    pub id: i64,
    pub login: String,
    pub name: Option<String>,
}

#[derive(Deserialize)]
pub struct GithubEmail {
    pub email: String,
    pub primary: bool,
    pub verified: bool,
}

pub async fn github_get<T: serde::de::DeserializeOwned>(
    api: &reqwest::Client,
    url: &str,
    token: &str,
) -> Result<T, AppError> {
    let res = api
        .get(url)
        .bearer_auth(token)
        .header("User-Agent", "stock-strategies-app")
        .header("Accept", "application/vnd.github+json")
        .send()
        .await?
        .error_for_status()?;
    Ok(res.json::<T>().await?)
}

pub async fn resolve_user(
    db: &PgPool,
    github_id: &str,
    name: &str,
    email: &str,
) -> Result<Uuid, AppError> {
    if let Some((user_id,)) = sqlx::query_as::<_, (Uuid,)>(
        "SELECT user_id FROM oauth_accounts WHERE provider = 'github' AND provider_user_id = $1",
    )
    .bind(github_id)
    .fetch_optional(db)
    .await?
    {
        return Ok(user_id);
    }

    let mut tx: sqlx::Transaction<'_, sqlx::Postgres> = db.begin().await?;

    let existing = sqlx::query_as::<_, (Uuid,)>("SELECT id FROM users WHERE lower(email) = $1")
        .bind(email)
        .fetch_optional(&mut *tx)
        .await?;

    let user_id = match existing {
        Some((id,)) => id,
        None => sqlx::query_as::<_, (Uuid,)>(
            "INSERT INTO users (name, email) VALUES ($1, $2) RETURNING id",
        )
        .bind(name)
        .bind(email)
        .fetch_one(&mut *tx)
        .await?
        .0,
    };

    sqlx::query(
        "INSERT INTO oauth_accounts (provider, provider_user_id, user_id)
         VALUES ('github', $1, $2)",
    )
    .bind(github_id)
    .bind(user_id)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(user_id)
}