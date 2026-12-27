use super::dto::{LoginRequest, RegisterRequest};
use super::password::{compare_password, hash_password};
use super::repositiory::{create_session, create_user, user_by_email};
use super::session::{generate_token, hash_token};
use super::validation::{
    validate_email, validate_fullname, validate_login_password, validate_password,
    validate_username,
};
use chrono::{Duration, Utc};
use sqlx::PgPool;
use tokio::task::spawn_blocking;

use uuid::Uuid;

#[derive(Debug)]
pub enum AuthError {
    Validation(String),
    Hashing(argon2::password_hash::Error),
    Database(sqlx::Error),
    Task(tokio::task::JoinError),
    TokenError(getrandom::Error),
    InvalidCredentials,
}

pub struct LoginResponse {
    pub id: Uuid,
    pub username: String,
    pub token: String,
}

pub fn validate_all(payload: &RegisterRequest) -> Result<(), String> {
    validate_email(&payload.email)?;
    validate_fullname(&payload.full_name)?;
    validate_password(&payload.password)?;
    validate_username(payload.username.as_str())?;

    Ok(())
}

pub async fn register_user(pool: &PgPool, payload: RegisterRequest) -> Result<Uuid, AuthError> {
    validate_all(&payload).map_err(AuthError::Validation)?;
    let password = payload.password;
    let password_hash = spawn_blocking(move || hash_password(&password))
        .await
        .map_err(AuthError::Task)?
        .map_err(AuthError::Hashing)?;
    let user_id = create_user(
        pool,
        &payload.username,
        &payload.full_name,
        &payload.email,
        &password_hash,
        &payload.role,
    )
    .await
    .map_err(AuthError::Database)?;
    Ok(user_id)
}

pub async fn login_user(pool: &PgPool, payload: LoginRequest) -> Result<LoginResponse, AuthError> {
    validate_email(&payload.email).map_err(AuthError::Validation)?;
    validate_login_password(&payload.password).map_err(AuthError::Validation)?;
    let user = user_by_email(&pool, &payload.email)
        .await
        .map_err(AuthError::Database)?
        .ok_or(AuthError::InvalidCredentials)?;
    let verify = spawn_blocking(move || compare_password(&payload.password, &user.password_hash))
        .await
        .map_err(AuthError::Task)?
        .map_err(AuthError::Hashing)?;
    fn check_status(status: &str) -> bool {
        status == "ACTIVE"
    }
    if !verify {
        return Err(AuthError::InvalidCredentials);
    }
    if verify && check_status(&user.status) {
        let token = generate_token().map_err(AuthError::TokenError)?;
        let token_hash = hash_token(&token);
        let now = Utc::now();
        let expires_at = now + Duration::hours(24);
        create_session(pool, user.id, &token_hash, expires_at)
            .await
            .map_err(AuthError::Database)?;
        let login = LoginResponse {
            id: user.id,
            username: user.username,
            token: token,
        };
        Ok(login)
    } else {
        Err(AuthError::InvalidCredentials)
    }
}
