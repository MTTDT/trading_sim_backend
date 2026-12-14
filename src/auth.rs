use argon2::{
    password_hash::{
        rand_core::{OsRng, RngCore},
        PasswordHash, PasswordHasher, PasswordVerifier, SaltString,
    },
    Argon2,
};
use axum::{
    extract::{FromRequestParts, Request},
    http::request::Parts,
    middleware::Next,
    response::Response,
};
use axum_extra::extract::cookie::{Cookie, CookieJar, SameSite};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use sqlx::PgPool;
use tower_sessions::{cookie::time::Duration, Expiry, SessionManagerLayer};
use uuid::Uuid;

use crate::session_store::PgSessionStore;
use crate::state::AppError;
use crate::user::User;

pub const MIN_PASSWORD: usize = 8;
const ACCESS_COOKIE: &str = "access_token";
const REFRESH_COOKIE: &str = "refresh_token";
const ACCESS_MINUTES: i64 = 15;
const REFRESH_DAYS: i64 = 7;



#[derive(Serialize, Deserialize, Clone)]
pub struct Claims {
    pub sub: Uuid,
    pub role: String,
    pub exp: usize,
}

#[derive(Deserialize, utoipa::ToSchema)]
pub struct RegisterRequest {
    pub name: String,
    pub email: String,
    pub password: String,
}

#[derive(Deserialize, utoipa::ToSchema)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

#[derive(sqlx::FromRow)]
pub struct Credentials {
    pub id: Uuid,
    pub name: String,
    pub email: String,
    pub role: String,
    pub password_hash: Option<String>,
}



pub async fn session_layer(
    db: PgPool,
) -> Result<SessionManagerLayer<PgSessionStore>, sqlx::Error> {
    let store = PgSessionStore::new(db.clone());
    store.migrate().await?;

    let cleaner = store.clone();
    tokio::spawn(async move {
        let mut tick = tokio::time::interval(std::time::Duration::from_secs(3600));
        loop {
            tick.tick().await;
            if let Err(e) = cleaner.delete_expired().await {
                tracing::warn!("session cleanup failed: {e}");
            }
            if let Err(e) = sqlx::query("DELETE FROM refresh_tokens WHERE expires_at < now()")
                .execute(&db)
                .await
            {
                tracing::warn!("refresh token cleanup failed: {e}");
            }
        }
    });

    Ok(SessionManagerLayer::new(store)
        .with_secure(!cfg!(debug_assertions))
        .with_same_site(SameSite::Lax)
        .with_expiry(Expiry::OnInactivity(Duration::minutes(30))))
}



fn jwt_secret() -> Result<String, AppError> {
    std::env::var("JWT_SECRET").map_err(|_| AppError::Internal("missing JWT_SECRET".into()))
}

pub fn issue_jwt(user_id: Uuid, role: &str) -> Result<String, AppError> {
    let exp = (chrono::Utc::now() + chrono::Duration::minutes(ACCESS_MINUTES)).timestamp() as usize;
    jsonwebtoken::encode(
        &jsonwebtoken::Header::default(),
        &Claims { sub: user_id, role: role.into(), exp },
        &jsonwebtoken::EncodingKey::from_secret(jwt_secret()?.as_bytes()),
    )
    .map_err(|e| AppError::Internal(format!("jwt encode failed: {e}")))
}

fn hash_token(raw: &str) -> String {
    hex::encode(Sha256::digest(raw.as_bytes()))
}

fn cookie(name: &'static str, value: String, max_age: Duration) -> Cookie<'static> {
    Cookie::build((name, value))
        .http_only(true)
        .same_site(SameSite::Lax)
        .secure(!cfg!(debug_assertions))
        .path("/")
        .max_age(max_age)
        .build()
}

pub async fn start_session(
    db: &PgPool,
    jar: CookieJar,
    user_id: Uuid,
    role: &str,
) -> Result<CookieJar, AppError> {
    let mut bytes = [0u8; 32];
    OsRng.fill_bytes(&mut bytes);
    let raw = hex::encode(bytes);

    sqlx::query(
        "INSERT INTO refresh_tokens (user_id, token_hash, expires_at)
         VALUES ($1, $2, now() + make_interval(days => $3))",
    )
    .bind(user_id)
    .bind(hash_token(&raw))
    .bind(REFRESH_DAYS as i32)
    .execute(db)
    .await?;

    let access = issue_jwt(user_id, role)?;
    Ok(jar
        .add(cookie(ACCESS_COOKIE, access, Duration::minutes(ACCESS_MINUTES)))
        .add(cookie(REFRESH_COOKIE, raw, Duration::days(REFRESH_DAYS))))
}

pub async fn rotate_refresh(db: &PgPool, raw: &str) -> Result<(Uuid, String), AppError> {
    sqlx::query_as::<_, (Uuid, String)>(
        "DELETE FROM refresh_tokens rt USING users u
         WHERE rt.token_hash = $1 AND rt.expires_at > now() AND u.id = rt.user_id
         RETURNING u.id, u.role",
    )
    .bind(hash_token(raw))
    .fetch_optional(db)
    .await?
    .ok_or(AppError::Unauthorized)
}

pub async fn end_session(db: &PgPool, jar: CookieJar) -> Result<CookieJar, AppError> {
    if let Some(c) = jar.get(REFRESH_COOKIE) {
        sqlx::query("DELETE FROM refresh_tokens WHERE token_hash = $1")
            .bind(hash_token(c.value()))
            .execute(db)
            .await?;
    }
    Ok(jar
        .remove(Cookie::build((ACCESS_COOKIE, "")).path("/").build())
        .remove(Cookie::build((REFRESH_COOKIE, "")).path("/").build()))
}

pub fn refresh_token_from(jar: &CookieJar) -> Option<String> {
    jar.get(REFRESH_COOKIE).map(|c| c.value().to_string())
}



pub struct CurrentUser(pub Claims);

impl<S> FromRequestParts<S> for CurrentUser
where
    S: Send + Sync,
{
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        let jar = CookieJar::from_headers(&parts.headers);
        let token = jar.get(ACCESS_COOKIE).ok_or(AppError::Unauthorized)?.value();

        let data = jsonwebtoken::decode::<Claims>(
            token,
            &jsonwebtoken::DecodingKey::from_secret(jwt_secret()?.as_bytes()),
            &jsonwebtoken::Validation::default(),
        )
        .map_err(|_| AppError::Unauthorized)?;

        Ok(CurrentUser(data.claims))
    }
}


pub async fn hash_password(password: String) -> Result<String, AppError> {
    tokio::task::spawn_blocking(move || {
        let salt = SaltString::generate(&mut OsRng);
        Argon2::default()
            .hash_password(password.as_bytes(), &salt)
            .map(|h| h.to_string())
    })
    .await
    .map_err(|e| AppError::Internal(format!("hash task failed: {e}")))?
    .map_err(|e| AppError::Internal(format!("hashing failed: {e}")))
}

pub async fn verify_password(password: String, hash: String) -> bool {
    tokio::task::spawn_blocking(move || {
        PasswordHash::new(&hash)
            .map(|parsed| {
                Argon2::default()
                    .verify_password(password.as_bytes(), &parsed)
                    .is_ok()
            })
            .unwrap_or(false)
    })
    .await
    .unwrap_or(false)
}

pub fn valid_email(email: &str) -> bool {
    let mut parts = email.splitn(2, '@');
    matches!((parts.next(), parts.next()), (Some(l), Some(d)) if !l.is_empty() && d.contains('.'))
}



pub async fn create_user(
    db: &PgPool,
    name: &str,
    email: &str,
    password_hash: &str,
) -> Result<User, sqlx::Error> {
    sqlx::query_as::<_, User>(
        "INSERT INTO users (name, email, password_hash) VALUES ($1, $2, $3)
         RETURNING id, name, email, role",
    )
    .bind(name)
    .bind(email)
    .bind(password_hash)
    .fetch_one(db)
    .await
}

pub async fn find_credentials_by_email(
    db: &PgPool,
    email: &str,
) -> Result<Option<Credentials>, sqlx::Error> {
    sqlx::query_as::<_, Credentials>(
        "SELECT id, name, email, role, password_hash FROM users WHERE lower(email) = $1",
    )
    .bind(email)
    .fetch_optional(db)
    .await
}