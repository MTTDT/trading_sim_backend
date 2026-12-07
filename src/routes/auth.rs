use axum::{
    extract::State,
    http::StatusCode,
    routing::{get, post},
    Json, Router,
};
use axum_extra::extract::cookie::CookieJar;

use crate::auth::{
    create_user, end_session, find_credentials_by_email, hash_password, refresh_token_from,
    rotate_refresh, start_session, valid_email, verify_password, CurrentUser, LoginRequest,
    RegisterRequest, MIN_PASSWORD,
};
use crate::state::{AppError, AppState};
use crate::user::User;

use super::oauth;

pub async fn register(
    State(state): State<AppState>,
    jar: CookieJar,
    Json(req): Json<RegisterRequest>,
) -> Result<(StatusCode, CookieJar, Json<User>), AppError> {
    let name = req.name.trim().to_string();
    let email = req.email.trim().to_lowercase();

    if name.is_empty() {
        return Err(AppError::Validation("Name is required".into()));
    }
    if !valid_email(&email) {
        return Err(AppError::Validation("Enter a valid email address".into()));
    }
    if req.password.len() < MIN_PASSWORD {
        return Err(AppError::Validation(format!(
            "Password must be at least {MIN_PASSWORD} characters"
        )));
    }

    let hash = hash_password(req.password).await?;
    let user = create_user(&state.inner.db, &name, &email, &hash).await?;

    let jar = start_session(&state.inner.db, jar, user.id, &user.role).await?;
    Ok((StatusCode::CREATED, jar, Json(user)))
}

pub async fn login(
    State(state): State<AppState>,
    jar: CookieJar,
    Json(req): Json<LoginRequest>,
) -> Result<(CookieJar, Json<User>), AppError> {
    let email = req.email.trim().to_lowercase();

    let Some(row) = find_credentials_by_email(&state.inner.db, &email).await? else {
        return Err(AppError::Unauthorized);
    };
    let Some(hash) = row.password_hash else {
        return Err(AppError::Unauthorized);
    };
    if !verify_password(req.password, hash).await {
        return Err(AppError::Unauthorized);
    }

    let jar = start_session(&state.inner.db, jar, row.id, &row.role).await?;
    Ok((
        jar,
        Json(User { id: row.id, name: row.name, email: row.email, role: row.role }),
    ))
}

pub async fn refresh(
    State(state): State<AppState>,
    jar: CookieJar,
) -> Result<(CookieJar, StatusCode), AppError> {
    let raw = refresh_token_from(&jar).ok_or(AppError::Unauthorized)?;
    let (user_id, role) = rotate_refresh(&state.inner.db, &raw).await?;
    let jar = start_session(&state.inner.db, jar, user_id, &role).await?;
    Ok((jar, StatusCode::NO_CONTENT))
}

pub async fn logout(
    State(state): State<AppState>,
    jar: CookieJar,
) -> Result<(CookieJar, StatusCode), AppError> {
    let jar = end_session(&state.inner.db, jar).await?;
    Ok((jar, StatusCode::NO_CONTENT))
}

pub async fn me(
    State(state): State<AppState>,
    CurrentUser(claims): CurrentUser,
) -> Result<Json<User>, AppError> {
    match User::get_by_id(&state.inner.db, claims.sub).await? {
        Some(user) => Ok(Json(user)),
        None => Err(AppError::Unauthorized),
    }
}
