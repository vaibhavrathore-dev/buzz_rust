use sqlx::{PgPool, pool};
use uuid::Uuid;

use crate::auth::password;

pub async fn create_user(
    pool: &PgPool,
    username: &str,
    full_name: &str,
    email: &str,
    password_hash: &str,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar::<_, Uuid>(
        "INSERT INTO users (username,full_name,email,password_hash)
            VALUES ($1,$2,$3,$4)
        RETURNING id",
    )
    .bind(username)
    .bind(full_name)
    .bind(email)
    .bind(password_hash)
    .fetch_one(pool)
    .await
}
