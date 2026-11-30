use super::dto::RegisterRequest;
use super::service::{register_user,AuthError};
use axum::{Json,extract::State,http::StatusCode};
use sqlx::PgPool;

pub async fn register(State(pool):State<PgPool>,Json(payload): Json<RegisterRequest>) -> (StatusCode, String){
    match register_user(&pool,payload).await{
        Ok(user_id) => {
            (
                StatusCode :: CREATED,
                format!("User registered successfully: {}",user_id),
            )
        }
        Err(AuthError::Validation(error)) =>{
            (StatusCode::BAD_REQUEST,error)
        }
        Err(AuthError::Database(error)) =>{
            if let Some(db_error) = error.as_database_error(){
                if db_error.is_unique_violation(){
                    return(
                        StatusCode::CONFLICT,
                        "Username or email already exists".to_string(),
                    );
                }
            }
            tracing::error!("Database error during registration:{}",error);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Registration failed".to_string(),
            )
        }
        Err(AuthError::Hashing(error)) => {
            tracing::error!("Password hashing failes:{}",error);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Registration failed".to_string(),
            )
        }
        Err(AuthError::Task(error)) => {
            tracing::error!("Blocking task failed:{}",error);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Registration failed".to_string(),
            )
        }
    }
} 