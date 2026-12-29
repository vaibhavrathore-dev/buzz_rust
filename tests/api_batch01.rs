#[path = "../src/academic/mod.rs"]
mod academic;
#[path = "../src/auth/mod.rs"]
mod auth;
use axum::{
    Router, middleware,
    routing::{get, post},
};

async fn request(base: &str, path: &str, token: Option<&str>, data: Option<&str>) -> (u16, String) {
    let url = format!("{base}{path}");
    let token = token.map(str::to_owned);
    let data = data.map(str::to_owned);
    tokio::task::spawn_blocking(move || {
        let mut cmd = std::process::Command::new("curl");
        cmd.args([
            "--silent",
            "--show-error",
            "--max-time",
            "10",
            "-w",
            "\n%{http_code}",
        ]);
        if let Some(t) = token {
            cmd.args(["-H", &format!("Authorization: Bearer {t}")]);
        }
        if let Some(d) = data {
            cmd.args(["-H", "Content-Type: application/json", "--data", &d]);
        }
        let out = cmd.arg(url).output().unwrap();
        assert!(out.status.success());
        let text = String::from_utf8(out.stdout).unwrap();
        let (body, status) = text.rsplit_once('\n').unwrap();
        (status.parse().unwrap(), body.to_owned())
    })
    .await
    .unwrap()
}

#[tokio::test]
#[ignore = "requires BUZZ_AUDIT_TEST_DATABASE_URL; all API writes are rolled back"]
async fn existing_api_on_corrected_database() {
    let pool = sqlx::postgres::PgPoolOptions::new()
        .max_connections(1)
        .connect(&std::env::var("BUZZ_AUDIT_TEST_DATABASE_URL").unwrap())
        .await
        .unwrap();
    let db: String = sqlx::query_scalar("SELECT current_database()")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(db, "buzz_schema_audit");
    sqlx::query("BEGIN").execute(&pool).await.unwrap();
    let protected = Router::new()
        .route("/me", get(auth::handlers::me_by_id))
        .route("/logout", post(auth::handlers::log_out))
        .route("/colleges", get(academic::handlers::go_college))
        .route(
            "/colleges/{college_id}/departments",
            get(academic::handlers::go_department),
        )
        .route(
            "/colleges/{cd_id}/programs",
            get(academic::handlers::go_programs),
        )
        .route("/enroll", post(academic::handlers::go_students))
        .route_layer(middleware::from_fn_with_state(
            pool.clone(),
            auth::middleware::auth_middleware,
        ));
    let app = Router::new()
        .route("/register", post(auth::handlers::register))
        .route("/login", post(auth::handlers::login))
        .merge(protected)
        .with_state(pool.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let server = tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    let mut checks = Vec::new();
    checks.push((
        "unauthenticated colleges",
        request(&base, "/colleges", None, None).await.0,
        401,
    ));
    let registration = r#"{"username":"batch01_api","full_name":"Batch Test","email":"batch01_api@example.com","password":"TestBatch01!secure","role":"student"}"#;
    checks.push((
        "register",
        request(&base, "/register", None, Some(registration))
            .await
            .0,
        201,
    ));
    let login = request(
        &base,
        "/login",
        None,
        Some(r#"{"email":"batch01_api@example.com","password":"TestBatch01!secure"}"#),
    )
    .await;
    checks.push(("login", login.0, 201));
    let token = login.1.split("Your token is ").nth(1).unwrap_or("");
    let (college, department): (i32, i32) =
        sqlx::query_as("SELECT college_id,id FROM college_departments ORDER BY id LIMIT 1")
            .fetch_one(&pool)
            .await
            .unwrap();
    for path in [
        "/me".to_string(),
        "/colleges".to_string(),
        format!("/colleges/{college}/departments"),
        format!("/colleges/{department}/programs"),
    ] {
        let result = request(&base, &path, Some(token), None).await;
        checks.push(("authenticated GET", result.0, 200));
        if result.0 == 200 {
            assert!(serde_json::from_str::<serde_json::Value>(&result.1).is_ok());
        }
    }
    let body = format!(
        r#"{{"student_id":"00000000-0000-0000-0000-000000000000","program_id":-1,"college_d_id":{department},"batch_year":2026,"uni_roll_no":"test","college_roll_no":"test"}}"#
    );
    let enroll = request(&base, "/enroll", Some(token), Some(&body)).await;
    checks.push(("enrollment API", enroll.0, 200));
    let enrollment_ok = enroll.1.contains("STUDENT_PROFILE_NOT_FOUND");
    checks.push((
        "logout",
        request(&base, "/logout", Some(token), Some("{}")).await.0,
        200,
    ));
    checks.push((
        "revoked session",
        request(&base, "/me", Some(token), None).await.0,
        401,
    ));
    server.abort();
    sqlx::query("ROLLBACK").execute(&pool).await.unwrap();
    for (name, actual, expected) in checks {
        assert_eq!(actual, expected, "{name}");
    }
    assert!(enrollment_ok);
}
