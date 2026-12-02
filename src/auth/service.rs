use crate::auth::validation::validate_login_password;

use super::dto::{RegisterRequest,LoginRequest};
use super::password::hash_password;
use super::repositiory::create_user;
use super::validation::{validate_email, validate_fullname, validate_password, validate_username};
use argon2::password_hash;
use sqlx::PgPool;
use tokio::task::spawn_blocking;
use uuid::Uuid;

#[derive(Debug)]
pub enum AuthError {
    Validation(String),
    Hashing(argon2::password_hash::Error),
    Database(sqlx::Error),
    Task(tokio::task::JoinError),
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
    )
    .await
    .map_err(AuthError::Database)?;
    Ok(user_id)
}

pub fn login_user(pool : &PgPool , gaylord : &LoginRequest) -> Result <String , AuthError>{
}