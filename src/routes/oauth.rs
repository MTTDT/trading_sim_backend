use axum::{
    extract::{Query, State},
    response::Redirect,

};
use axum_extra::extract::cookie::CookieJar;
use oauth2::{AuthorizationCode, CsrfToken, Scope, TokenResponse};
use tower_sessions::Session;

use crate::auth::start_session;
use crate::oauth::{
    frontend_url, github_client, github_get, resolve_user, CallbackParams, GithubEmail,
    GithubUser, STATE_KEY,
};
use crate::state::{AppError, AppState};

pub async fn github_login(session: Session) -> Result<Redirect, AppError> {
    let client = github_client()?;
    let (url, csrf) = client
        .authorize_url(CsrfToken::new_random)
        .add_scope(Scope::new("read:user".into()))
        .add_scope(Scope::new("user:email".into()))
        .url();

    session.insert(STATE_KEY, csrf.secret().to_string()).await?;
    Ok(Redirect::to(url.as_str()))
}

pub async fn github_callback(
    State(app): State<AppState>,
    session: Session,
    jar: CookieJar,
    Query(params): Query<CallbackParams>,
) -> Result<(CookieJar, Redirect), AppError> {
    let expected: Option<String> = session.remove(STATE_KEY).await?;
    if expected.as_deref() != Some(params.state.as_str()) {
        return Err(AppError::BadRequest("Invalid OAuth state".into()));
    }

    let client = github_client()?;
    let http = oauth2::reqwest::ClientBuilder::new()
        .redirect(oauth2::reqwest::redirect::Policy::none())
        .build()?;

    let token = client
        .exchange_code(AuthorizationCode::new(params.code))
        .request_async(&http)
        .await
        .map_err(|e| AppError::Internal(format!("github token exchange failed: {e}")))?;
    let access_token = token.access_token().secret().to_string();

    let api = reqwest::Client::new();
    let gh_user: GithubUser =
        github_get(&api, "https://api.github.com/user", &access_token).await?;
    let gh_emails: Vec<GithubEmail> =
        github_get(&api, "https://api.github.com/user/emails", &access_token).await?;

    let Some(email) = gh_emails
        .into_iter()
        .find(|e| e.primary && e.verified)
        .map(|e| e.email.to_lowercase())
    else {
        return Err(AppError::BadRequest(
            "Your GitHub account has no verified primary email".into(),
        ));
    };
    let name = gh_user.name.unwrap_or(gh_user.login);

    let user_id = resolve_user(&app.inner.db, &gh_user.id.to_string(), &name, &email).await?;

    let role: String = sqlx::query_scalar("SELECT role FROM users WHERE id = $1")
        .bind(user_id)
        .fetch_one(&app.inner.db)
        .await?;

    // Creates the refresh token row and sets access_token + refresh_token cookies.
    let jar = start_session(&app.inner.db, jar, user_id, &role).await?;
    Ok((jar, Redirect::to(&frontend_url())))
}

