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

#[utoipa::path(
    post,
    path = "/auth/register",
    operation_id = "auth_register",
    request_body(content = RegisterRequest, example = json!({
        "name": "Jonas Jonaitis", "email": "jonas@example.com", "password": "slaptazodis123"
    })),
    responses(
        (status = 201, description = "User registered, session cookies set", body = User, example = json!({
            "id": "3fa85f64-5717-4562-b3fc-2c963f66afa6", "name": "Jonas Jonaitis",
            "email": "jonas@example.com", "role": "user"
        })),
        (status = 400, description = "Malformed JSON"),
        (status = 409, description = "Email already exists"),
        (status = 415, description = "Content-Type is not application/json"),
        (status = 422, description = "Empty name, invalid email or password too short")
    ),
    tag = "auth"
)]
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

#[utoipa::path(
    post,
    path = "/auth/login",
    operation_id = "auth_login",
    request_body(content = LoginRequest, example = json!({
        "email": "jonas@example.com", "password": "slaptazodis123"
    })),
    responses(
        (status = 200, description = "Logged in, session cookies set", body = User, example = json!({
            "id": "3fa85f64-5717-4562-b3fc-2c963f66afa6", "name": "Jonas Jonaitis",
            "email": "jonas@example.com", "role": "user"
        })),
        (status = 400, description = "Malformed JSON"),
        (status = 401, description = "Wrong email or password"),
        (status = 415, description = "Content-Type is not application/json"),
        (status = 422, description = "Missing fields")
    ),
    tag = "auth"
)]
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

#[utoipa::path(
    post,
    path = "/auth/refresh",
    operation_id = "auth_refresh",
    responses(
        (status = 204, description = "Session renewed, new cookies set"),
        (status = 401, description = "Refresh cookie missing or invalid")
    ),
    tag = "auth"
)]
pub async fn refresh(
    State(state): State<AppState>,
    jar: CookieJar,
) -> Result<(CookieJar, StatusCode), AppError> {
    let raw = refresh_token_from(&jar).ok_or(AppError::Unauthorized)?;
    let (user_id, role) = rotate_refresh(&state.inner.db, &raw).await?;
    let jar = start_session(&state.inner.db, jar, user_id, &role).await?;
    Ok((jar, StatusCode::NO_CONTENT))
}

#[utoipa::path(
    post,
    path = "/auth/logout",
    operation_id = "auth_logout",
    responses(
        (status = 204, description = "Logged out")
    ),
    tag = "auth"
)]
pub async fn logout(
    State(state): State<AppState>,
    jar: CookieJar,
) -> Result<(CookieJar, StatusCode), AppError> {
    let jar = end_session(&state.inner.db, jar).await?;
    Ok((jar, StatusCode::NO_CONTENT))
}

#[utoipa::path(
    get,
    path = "/auth/me",
    operation_id = "auth_me",
    responses(
        (status = 200, description = "Current user", body = User, example = json!({
            "id": "3fa85f64-5717-4562-b3fc-2c963f66afa6", "name": "Jonas Jonaitis",
            "email": "jonas@example.com", "role": "user"
        })),
        (status = 401, description = "Not logged in")
    ),
    tag = "auth"
)]
pub async fn me(
    State(state): State<AppState>,
    CurrentUser(claims): CurrentUser,
) -> Result<Json<User>, AppError> {
    match User::get_by_id(&state.inner.db, claims.sub).await? {
        Some(user) => Ok(Json(user)),
        None => Err(AppError::Unauthorized),
    }
}