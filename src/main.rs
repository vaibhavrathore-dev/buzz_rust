mod academic;
mod auth;
use academic::handlers::{go_college, go_department, go_programs, go_sections, go_students,go_membership,go_profile,go_subjects,
    go_timeweek,go_timedaily};
use auth::handlers::{log_out, login, me_by_id, register};
use auth::middleware::auth_middleware;
use axum::http::{HeaderValue, Method, header};
use axum::{Router, extract::State, middleware, routing::get, routing::post};
use sqlx::PgPool;
use tower_http::cors::CorsLayer;
use tower_http::trace::TraceLayer;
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
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info,tower_http=debug".into()),
        )
        .init();
    let database_url = std::env::var("DATABASE_URL").expect("Database url is missing");
    let cors = CorsLayer::new()
        .allow_origin([
            HeaderValue::from_static("http://127.0.0.1:5500"),
            HeaderValue::from_static("http://localhost:5500"),
        ])
        .allow_methods([Method::GET, Method::POST])
        .allow_headers([header::CONTENT_TYPE, header::AUTHORIZATION]);
    let pool = PgPool::connect(&database_url)
        .await
        .expect("Couldn't load it ");
    tracing::info!("Service is Running");
    let protected_routes = Router::new()
        .route("/me", get(me_by_id))
        .route("/logout", post(log_out))
        .route("/colleges", get(go_college))
        .route("/colleges/{college_id}/departments", get(go_department))
        .route("/colleges/{cd_id}/programs", get(go_programs))
        .route("/enrollments", post(go_students))
        .route("/sections", get(go_sections))
        .route("/join_section" , post(go_membership))
        .route("/me/enrollments/{enrollment_id}",get(go_profile))
        .route("/enrollments/{enrollment_id}/subjects",get(go_subjects))
        .route("/enrollments/{enrollment_id}/timetable",get(go_timeweek))
        .route("/enrollments/{enrollment_id}/timetable/today",get(go_timedaily))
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
        .layer(TraceLayer::new_for_http())
        .layer(cors)
        .with_state(pool);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();
    axum::serve(listener, app).await.unwrap();
}
