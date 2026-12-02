//! `ApiAuthController`: JSON registration, login, logout, and session check under `/api/v1/auth`.
//! Routes are defined in `routes::api_auth`.

use actix_web::cookie::{Cookie, SameSite, time::Duration as CookieDuration};
use actix_web::{HttpRequest, HttpResponse, web};

use crate::AppState;
use crate::auth_middleware::{AuthenticatedUser, SESSION_COOKIE_NAME, extract_session_token};
use crate::error::ApiError;
use crate::models::{
    AuthSession, ForgotPasswordRequest, LoginRequest, RegisterUser, ResetPasswordRequest,
    UpdateOwnProfileRequest, User, clean_email, validate_email, validate_password,
};

const SESSION_MAX_AGE_SECS: i64 = 7 * 24 * 60 * 60;

fn build_session_cookie(value: &str, max_age_secs: i64) -> Cookie<'static> {
    Cookie::build(SESSION_COOKIE_NAME, value.to_owned())
        .path("/")
        .http_only(true)
        .same_site(SameSite::Lax)
        .max_age(CookieDuration::seconds(max_age_secs))
        .finish()
}

/// Registers a new user account from the validated request body.
#[utoipa::path(
    post,
    path = "/api/v1/auth/register",
    tag = "ApiAuthController",
    request_body = RegisterUser,
    responses(
        (status = 201, description = "User registered as unverified", body = User),
        (status = 400, description = "Invalid fields or duplicate email"),
        (status = 403, description = "Role cannot self-register"),
    ),
)]
pub async fn register(
    state: web::Data<AppState>,
    body: web::Json<RegisterUser>,
) -> Result<HttpResponse, ApiError> {
    let user = state.users.register(&body).await?;
    let text = format!(
        "Hello {name},\n\nYour account is created and waits for government-paper verification. \
         You will be notified once the administration reviews your documents.\n",
        name = user.full_name,
    );
    if let Err(err) = state
        .mail
        .send(&user.email, "Welcome to the Alumni Tracking System", &text)
        .await
    {
        log::warn!("registration mail failed: {err}");
    }
    Ok(HttpResponse::Created().json(user))
}

/// Requests a password reset mail with a single-use link. Answers `204` for
/// every email address so callers cannot learn which accounts exist.
#[utoipa::path(
    post,
    path = "/api/v1/auth/forgot-password",
    tag = "ApiAuthController",
    request_body = ForgotPasswordRequest,
    responses((status = 204, description = "Request accepted")),
)]
pub async fn forgot_password(
    state: web::Data<AppState>,
    body: web::Json<ForgotPasswordRequest>,
) -> Result<HttpResponse, ApiError> {
    if validate_email(&body.email).is_ok()
        && let Ok(Some(user)) = state.users.find_by_email(&clean_email(&body.email)).await
        && user.is_active
    {
        let token = state.password_resets.create(user.id).await?;
        let text = format!(
            "Hello {name},\n\nA password reset was requested for your account. \
             Open this link within one hour to choose a new password:\n\n\
             {base}/reset-password?token={token}\n\n\
             If you did not request it, you can ignore this message.\n",
            name = user.full_name,
            base = state.app_base_url,
        );
        if let Err(err) = state
            .mail
            .send(&user.email, "Password reset requested", &text)
            .await
        {
            log::warn!("password reset mail failed: {err}");
        }
    }
    Ok(HttpResponse::NoContent().finish())
}

/// Sets a new password from a single-use reset token and revokes the user's
/// sessions.
#[utoipa::path(
    post,
    path = "/api/v1/auth/reset-password",
    tag = "ApiAuthController",
    request_body = ResetPasswordRequest,
    responses(
        (status = 204, description = "Password changed and sessions revoked"),
        (status = 400, description = "Invalid or expired token, or invalid password"),
    ),
)]
pub async fn reset_password(
    state: web::Data<AppState>,
    body: web::Json<ResetPasswordRequest>,
) -> Result<HttpResponse, ApiError> {
    validate_password(&body.new_password)?;
    let user_id = state.password_resets.consume(&body.token).await?;
    state
        .users
        .set_password(user_id, &body.new_password)
        .await?;
    state.password_resets.delete_for_user(user_id).await?;
    state.sessions.revoke_for_user(user_id).await?;
    Ok(HttpResponse::NoContent().finish())
}

/// Authenticates a user and issues an `HttpOnly` session cookie.
#[utoipa::path(
    post,
    path = "/api/v1/auth/login",
    tag = "ApiAuthController",
    request_body = LoginRequest,
    responses(
        (status = 200, description = "Session created", body = AuthSession),
        (status = 400, description = "Invalid email or empty password"),
        (status = 401, description = "Wrong credentials or disabled account"),
    ),
)]
pub async fn login(
    state: web::Data<AppState>,
    body: web::Json<LoginRequest>,
) -> Result<HttpResponse, ApiError> {
    let user = state
        .users
        .authenticate(&body.email, &body.password)
        .await?;
    let (raw_token, expires_at) = state.sessions.create(user.id).await?;
    let cookie = build_session_cookie(&raw_token, SESSION_MAX_AGE_SECS);
    Ok(HttpResponse::Ok()
        .cookie(cookie)
        .json(AuthSession { user, expires_at }))
}

/// Revokes the active session and clears the session cookie.
#[utoipa::path(
    post,
    path = "/api/v1/auth/logout",
    tag = "ApiAuthController",
    responses((status = 204, description = "Logged out")),
)]
pub async fn logout(
    state: web::Data<AppState>,
    req: HttpRequest,
) -> Result<HttpResponse, ApiError> {
    if let Some(token) = extract_session_token(&req) {
        state.sessions.revoke(&token).await?;
    }
    let cleared = build_session_cookie("", 0);
    Ok(HttpResponse::NoContent().cookie(cleared).finish())
}

/// Returns the currently authenticated user for the active session cookie.
#[utoipa::path(
    get,
    path = "/api/v1/auth/me",
    tag = "ApiAuthController",
    responses(
        (status = 200, description = "Current authenticated user", body = User),
        (status = 401, description = "Missing, expired, or revoked session"),
    ),
)]
pub async fn me(AuthenticatedUser(user): AuthenticatedUser) -> Result<web::Json<User>, ApiError> {
    Ok(web::Json(user))
}

/// Updates the signed-in user's own profile fields or password.
#[utoipa::path(
    patch,
    path = "/api/v1/auth/me",
    tag = "ApiAuthController",
    request_body = UpdateOwnProfileRequest,
    responses(
        (status = 200, description = "Updated user profile", body = User),
        (status = 400, description = "Invalid profile field or missing current password"),
        (status = 401, description = "Missing session or incorrect current password"),
    ),
)]
pub async fn update_me(
    state: web::Data<AppState>,
    AuthenticatedUser(user): AuthenticatedUser,
    body: web::Json<UpdateOwnProfileRequest>,
) -> Result<web::Json<User>, ApiError> {
    let updated = state.users.update_own_profile(user.id, &body).await?;
    Ok(web::Json(updated))
}
