use super::dto::LoginRequest;
use sqlx::PgPool;
use uuid::Uuid;

#[derive(sqlx::FromRow)]
pub struct LoginUser {
    pub id: Uuid,
    pub username: String,
    pub password_hash: String,
    pub status: String,
}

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

pub async fn user_by_email(
    pool: &PgPool,
    payload: &LoginRequest,
) -> Result<Option<LoginUser>, sqlx::Error> {
    sqlx::query_as::<_, LoginUser>(
        "SELECT id,username,password_hash,status::text AS status
        FROM USERS
        WHERE LOWER(email) = LOWER($1)",
    )
    .bind(&payload.email)
    .fetch_optional(pool)
    .await
}
