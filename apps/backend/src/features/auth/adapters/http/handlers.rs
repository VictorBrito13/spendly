use axum::Json;
use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum_extra::extract::cookie::{Cookie, CookieJar, SameSite};
use time::Duration;
use uuid::Uuid;

use super::AuthUser;
use super::dto::{
    ChangePasswordRequest, LoginRequest, RegisterRequest, SessionResponse, UpdateUserRequest,
    UserResponse,
};
use crate::features::auth::application::AuthSession;
use crate::features::auth::domain::{Role, User};
use crate::shared::error::AppError;
use crate::shared::state::AppState;

const REFRESH_COOKIE: &str = "spendly_refresh";
const CSRF_COOKIE: &str = "spendly_csrf";
const COOKIE_PATH: &str = "/api/v1/auth";

pub async fn register(
    State(state): State<AppState>,
    Json(body): Json<RegisterRequest>,
) -> Result<(StatusCode, Json<UserResponse>), AppError> {
    let user = state.auth.register(&body.email, &body.password).await?;
    Ok((StatusCode::CREATED, Json(user.into())))
}

pub async fn login(
    State(state): State<AppState>,
    Json(body): Json<LoginRequest>,
) -> Result<(CookieJar, Json<SessionResponse>), AppError> {
    let session = state.auth.login(&body.email, &body.password).await?;
    Ok(session_response(&state, session))
}

pub async fn refresh(
    State(state): State<AppState>,
    jar: CookieJar,
    headers: HeaderMap,
) -> Result<(CookieJar, Json<SessionResponse>), AppError> {
    verify_csrf(&jar, &headers)?;
    let raw = jar
        .get(REFRESH_COOKIE)
        .map(|cookie| cookie.value().to_string())
        .ok_or_else(|| AppError::unauthorized("refresh_missing", "missing refresh token cookie"))?;

    let session = state.auth.refresh(&raw).await?;
    Ok(session_response(&state, session))
}

pub async fn logout(
    State(state): State<AppState>,
    _auth: AuthUser,
    jar: CookieJar,
    headers: HeaderMap,
) -> Result<(CookieJar, StatusCode), AppError> {
    verify_csrf(&jar, &headers)?;

    if let Some(raw) = jar.get(REFRESH_COOKIE) {
        state.auth.logout(raw.value()).await?;
    }

    let jar = jar
        .remove(removal(REFRESH_COOKIE))
        .remove(removal(CSRF_COOKIE));
    Ok((jar, StatusCode::NO_CONTENT))
}

pub async fn me(
    State(state): State<AppState>,
    auth: AuthUser,
) -> Result<Json<UserResponse>, AppError> {
    let user = state.auth.me(auth.id).await?;
    Ok(Json(user.into()))
}

pub async fn change_password(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(body): Json<ChangePasswordRequest>,
) -> Result<StatusCode, AppError> {
    state
        .auth
        .change_password(auth.id, &body.current_password, &body.new_password)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn list_users(
    State(state): State<AppState>,
    auth: AuthUser,
) -> Result<Json<Vec<UserResponse>>, AppError> {
    require_super_admin(auth.role)?;
    let users = state.auth.list_users().await?;
    Ok(Json(users.into_iter().map(UserResponse::from).collect()))
}

pub async fn update_user(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    Json(body): Json<UpdateUserRequest>,
) -> Result<Json<UserResponse>, AppError> {
    require_super_admin(auth.role)?;

    let role = match body.role.as_deref() {
        Some(value) => Some(
            Role::parse(value)
                .ok_or_else(|| AppError::validation("role must be 'user' or 'super_admin'"))?,
        ),
        None => None,
    };

    let user = state
        .auth
        .update_user(auth.role, id, role, body.active)
        .await?;
    Ok(Json(user.into()))
}

fn require_super_admin(role: Role) -> Result<(), AppError> {
    if role == Role::SuperAdmin {
        Ok(())
    } else {
        Err(AppError::forbidden(
            "forbidden",
            "the super_admin role is required",
        ))
    }
}

fn session_response(state: &AppState, session: AuthSession) -> (CookieJar, Json<SessionResponse>) {
    let AuthSession {
        user,
        access,
        refresh_token,
        refresh_expires_at,
    } = session;

    let csrf_token = csrf_token();
    let max_age = (refresh_expires_at - chrono::Utc::now())
        .num_seconds()
        .max(0);

    let jar = CookieJar::new()
        .add(refresh_cookie(&refresh_token, max_age, state.cookie_secure))
        .add(csrf_cookie(&csrf_token, max_age, state.cookie_secure));

    let body = SessionResponse {
        access_token: access.token,
        token_type: "Bearer",
        expires_in: access.expires_in,
        csrf_token,
        user: user_response(user),
    };

    (jar, Json(body))
}

fn user_response(user: User) -> UserResponse {
    user.into()
}

fn csrf_token() -> String {
    format!("{}{}", Uuid::new_v4().simple(), Uuid::new_v4().simple())
}

fn verify_csrf(jar: &CookieJar, headers: &HeaderMap) -> Result<(), AppError> {
    let cookie = jar
        .get(CSRF_COOKIE)
        .map(|cookie| cookie.value())
        .unwrap_or_default();
    let header = headers
        .get("x-csrf-token")
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default();

    if cookie.is_empty() || cookie != header {
        return Err(AppError::forbidden(
            "csrf_invalid",
            "invalid or missing CSRF token",
        ));
    }
    Ok(())
}

fn refresh_cookie(value: &str, max_age_secs: i64, secure: bool) -> Cookie<'static> {
    Cookie::build((REFRESH_COOKIE, value.to_string()))
        .http_only(true)
        .secure(secure)
        .same_site(SameSite::Strict)
        .path(COOKIE_PATH)
        .max_age(Duration::seconds(max_age_secs))
        .build()
}

fn csrf_cookie(value: &str, max_age_secs: i64, secure: bool) -> Cookie<'static> {
    Cookie::build((CSRF_COOKIE, value.to_string()))
        .http_only(false)
        .secure(secure)
        .same_site(SameSite::Strict)
        .path(COOKIE_PATH)
        .max_age(Duration::seconds(max_age_secs))
        .build()
}

fn removal(name: &'static str) -> Cookie<'static> {
    Cookie::build((name, "")).path(COOKIE_PATH).build()
}
