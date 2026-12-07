mod auth;
use auth::handlers::{register,login};
use axum::{Router, extract::State, routing::get, routing::post};
use sqlx::{PgPool};
async fn hello() -> &'static str {
    "Hello Friend"
}
async fn health(State(pool): State<PgPool>) -> &'static str {
    let result = sqlx::query("Select 1").execute(&pool).await;
    match result {
        Ok(_) => "Server and database are running",
        Err(_) => "Server is facing some problem",
    }
}

#[tokio::main]
async fn main() {
    dotenv::dotenv().ok();
    let database_url = std::env::var("DATABASE_URL").expect("Database url is missing");
    let pool = PgPool::connect(&database_url)
        .await
        .expect("Couldn't load it ");
    println!("Connected to Postrgres Sql");
    let app = Router::new()
        .route("/", get(hello))
        .route("/health", get(health))
        .route("/register", post(register))
        .route("/login",post(login))
        .with_state(pool);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();
    axum::serve(listener, app).await.unwrap();

}
