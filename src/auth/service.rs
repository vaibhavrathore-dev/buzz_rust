use super::dto::{LoginRequest, RegisterRequest};
use super::password::{compare_password, hash_password};
use super::repositiory::{LoginUser, create_user, user_by_email};
use super::validation::{
    validate_email, validate_fullname, validate_login_password, validate_password,
    validate_username,
};
use sqlx::{Error, PgPool};
use std::option;
use tokio::task::spawn_blocking;

use uuid::Uuid;

#[derive(Debug)]
pub enum AuthError {
    Validation(String),
    Hashing(argon2::password_hash::Error),
    Database(sqlx::Error),
    Task(tokio::task::JoinError),
    InvalidCredentials,
}

pub struct LoginResponse {
    pub id: Uuid,
    pub username: String,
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

pub async fn login_user(
    pool: PgPool,
    payload: LoginRequest,
) -> Result<Option<LoginResponse>, AuthError> {
    validate_email(&payload.email).map_err(AuthError::Validation)?;
    validate_login_password(&payload.password).map_err(AuthError::Validation)?;
    let user = user_by_email(&pool, &payload)
        .await
        .map_err(AuthError::Database)?
        .ok_or(AuthError::InvalidCredentials)?;
    let verify = spawn_blocking(move || compare_password(&payload.password, &user.password_hash))
        .await
        .map_err(AuthError::Task)?
        .map_err(AuthError::Hashing)?;
     fn check_status(status : &str) -> bool{
        if status=="ACTIVE"{
            return true
        }
        else{
            return false
        }
      }
        
    
    let login = LoginResponse {
        id: user.id,
        username: user.username,
    };
    let check = check_status(&user.status);
    if verify == true && check==true{
        Ok(Some(login))
    } else {
        Err(AuthError::InvalidCredentials)
    }
}
