use super::dto::{LoginRequest, RegisterRequest};
use super::repositiory::{AuthenticatedSession, UserProfile, logout, me};
use super::service::{AuthError, LoginResponse, login_user, register_user};
use axum::{
    Json,
    extract::{Extension, State},
    http::StatusCode,
};
use sqlx::PgPool;

pub async fn register(
    State(pool): State<PgPool>,
    Json(payload): Json<RegisterRequest>,
) -> (StatusCode, String) {
    match register_user(&pool, payload).await {
        Ok(user_id) => (
            StatusCode::CREATED,
            format!("User registered successfully: {}", user_id),
        ),
        Err(AuthError::Validation(error)) => (StatusCode::BAD_REQUEST, error),
        Err(AuthError::Database(error)) => {
            if let Some(db_error) = error.as_database_error() {
                if db_error.is_unique_violation() {
                    return (
                        StatusCode::CONFLICT,
                        "Username or email already exists".to_string(),
                    );
                }
            }
            tracing::error!("Database error during registration:{}", error);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Registration failed".to_string(),
            )
        }
        Err(AuthError::Hashing(error)) => {
            tracing::error!("Password hashing failes:{}", error);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Registration failed".to_string(),
            )
        }
        Err(AuthError::Task(error)) => {
            tracing::error!("Blocking task failed:{}", error);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Registration failed".to_string(),
            )
        }
        Err(AuthError::InvalidCredentials) => {
            (StatusCode::UNAUTHORIZED, "Just for compiling".to_string())
        }
        Err(AuthError::TokenError(error)) => {
            tracing::error!("Hashing failed:{}", error);
            (StatusCode::UNAUTHORIZED, "Just for compiling".to_string())
        }
    }
}
pub async fn login(
    State(pool): State<PgPool>,
    Json(payload): Json<LoginRequest>,
) -> (StatusCode, String) {
    match login_user(&pool, payload).await {
        Ok(LoginResponse {
            id,
            username,
            token,
        }) => (
            StatusCode::CREATED,
            format!(
                "Welcome back ! {}, Your id is {} , Your token is {}",
                username, id, token
            ),
        ),
        Err(AuthError::Validation(error)) => (StatusCode::BAD_REQUEST, error),
        Err(AuthError::Database(error)) => {
            tracing::error!("Database error during registration: {}", error);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Login failed due to database error".to_string(),
            )
        }
        Err(AuthError::Hashing(error)) => {
            tracing::error!("Login failed : {}", error);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Login failed due to hashing error".to_string(),
            )
        }
        Err(AuthError::Task(error)) => {
            tracing::error!("Login failed: {}", error);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Login failed due to Tasking error".to_string(),
            )
        }
        Err(AuthError::InvalidCredentials) => (
            StatusCode::UNAUTHORIZED,
            "Invalid email or password".to_string(),
        ),
        Err(AuthError::TokenError(error)) => {
            tracing::error!("Problem during hashing token:{}", error);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Loginfailed due to hashing error".to_string(),
            )
        }
    }
}

pub async fn me_by_id(
    State(pool): State<PgPool>,
    Extension(session): Extension<AuthenticatedSession>,
) -> Result<Json<UserProfile>, StatusCode> {
    let user = me(&pool, session.user_id)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let profile = user.ok_or(StatusCode::UNAUTHORIZED)?;
    Ok(Json(profile))
}

pub async fn log_out(
    State(pool): State<PgPool>,
    Extension(session): Extension<AuthenticatedSession>,
) -> Result<String, StatusCode> {
    logout(&pool, session.id)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok("Logout successful".to_string())
}
