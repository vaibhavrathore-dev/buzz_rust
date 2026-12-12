mod auth;
use auth::handlers::{log_out, login, me_by_id, register};
use auth::middleware::auth_middleware;
use axum::http::{HeaderValue, Method, header};
use axum::{Router, extract::State, middleware, routing::get, routing::post};
use sqlx::PgPool;
use tower_http::cors::CorsLayer;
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
    let cors = CorsLayer::new()
        .allow_origin([
            HeaderValue::from_static("http://127.0.0.1:5500"),
            HeaderValue::from_static("http://localhost :5500"),
        ])
        .allow_methods([Method::GET, Method::POST])
        .allow_headers([header::CONTENT_TYPE, header::AUTHORIZATION]);
    let pool = PgPool::connect(&database_url)
        .await
        .expect("Couldn't load it ");
    println!("Connected to Postrgres Sql");
    let protected_routes = Router::new()
        .route("/me", get(me_by_id))
        .route("/logout", post(log_out))
        .route_layer(middleware::from_fn_with_state(
            pool.clone(),
            auth_middleware,
        ));
    let app = Router::new()
        .route("/", get(hello))
        .route("/health", get(health))
        .route("/register", post(register))
        .route("/login", post(login))
        .merge(protected_routes)
        .layer(cors)
        .with_state(pool);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();
    axum::serve(listener, app).await.unwrap();
}
