use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

#[derive(sqlx::FromRow)]

pub struct LoginUser {
    pub id: Uuid,
    pub username: String,
    pub password_hash: String,
    pub status: String,
}
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct AuthenticatedSession {
    pub id: Uuid,
    pub user_id: Uuid,
}

#[derive(sqlx::FromRow, serde::Serialize)]
pub struct UserProfile {
    pub id: Uuid,
    pub username: String,
    pub email: String,
}

pub async fn create_user(
    pool: &PgPool,
    username: &str,
    full_name: &str,
    email: &str,
    password_hash: &str,
    role: &str,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar::<_, Uuid>(
        "INSERT INTO users (username,full_name,email,password_hash,role)
            VALUES ($1,$2,$3,$4,$5::user_role)
        RETURNING id",
    )
    .bind(username)
    .bind(full_name)
    .bind(email)
    .bind(password_hash)
    .bind(role)
    .fetch_one(pool)
    .await
}

pub async fn user_by_email(pool: &PgPool, email: &str) -> Result<Option<LoginUser>, sqlx::Error> {
    sqlx::query_as::<_, LoginUser>(
        "SELECT id,username,password_hash,status::text AS status
        FROM USERS
        WHERE LOWER(email) = LOWER($1)",
    )
    .bind(email)
    .fetch_optional(pool)
    .await
}

pub async fn create_session(
    pool: &PgPool,
    user_id: Uuid,
    token_hash: &[u8],
    expires_at: DateTime<Utc>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO sessions (user_id,token_hash,expires_at)
        VALUES ($1,$2,$3)",
    )
    .bind(user_id)
    .bind(token_hash)
    .bind(expires_at)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn check_session(
    pool: &PgPool,
    token_hash: &[u8],
) -> Result<Option<AuthenticatedSession>, sqlx::Error> {
    sqlx::query_as::<_, AuthenticatedSession>(
        "SELECT s.id, s.user_id
        FROM sessions AS s
        INNER JOIN users AS u
            ON s.user_id = u.id
        WHERE s.token_hash = $1
          AND s.expires_at > NOW()
          AND s.revoked_at IS NULL
          AND u.status = 'ACTIVE'",
    )
    .bind(token_hash)
    .fetch_optional(pool)
    .await
}

pub async fn me(pool: &PgPool, id: Uuid) -> Result<Option<UserProfile>, sqlx::Error> {
    sqlx::query_as::<_, UserProfile>("SELECT id ,username ,email FROM users WHERE id = $1")
        .bind(id)
        .fetch_optional(pool)
        .await
}

pub async fn logout(pool: &PgPool, id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE sessions SET revoked_at = NOW() WHERE id = $1 AND revoked_at is NULL")
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}
