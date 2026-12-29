#[path = "../src/academic/repository.rs"]
mod repository;

#[tokio::test]
#[ignore = "requires BUZZ_AUDIT_TEST_DATABASE_URL pointing to buzz_schema_audit"]
async fn enrollment_derives_college_from_program_department() {
    let url = std::env::var("BUZZ_AUDIT_TEST_DATABASE_URL").expect("test database URL required");
    let pool = sqlx::postgres::PgPoolOptions::new()
        .max_connections(1)
        .connect(&url)
        .await
        .unwrap();
    let db: String = sqlx::query_scalar("SELECT current_database()")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(db, "buzz_schema_audit");
    sqlx::query("BEGIN").execute(&pool).await.unwrap();
    sqlx::raw_sql("INSERT INTO colleges(id,name,location,category) OVERRIDING SYSTEM VALUE VALUES (-901,'Batch01 test','test','PUBLIC');
        INSERT INTO departments(id,name) OVERRIDING SYSTEM VALUE VALUES (-902,'Batch01 test');
        INSERT INTO college_departments(id,college_id,department_id) OVERRIDING SYSTEM VALUE VALUES (-903,-901,-902);
        INSERT INTO programs(id,college_d_id,program_name,abbreviation,total_duration_months,total_semesters) OVERRIDING SYSTEM VALUE VALUES (-904,-903,'Test','T',12,2);
        INSERT INTO curricula(id,program_id,version,effective_year,status) OVERRIDING SYSTEM VALUE VALUES (-905,-904,1,2026,'published');
        INSERT INTO users(id,username,email,password_hash,full_name) VALUES ('00000000-0000-0000-0000-000000000901','batch01_test','batch01_test@example.invalid','not-a-login-hash','Test');
        INSERT INTO students(id) VALUES ('00000000-0000-0000-0000-000000000901');")
        .execute(&pool).await.unwrap();
    let id = uuid::Uuid::parse_str("00000000-0000-0000-0000-000000000901").unwrap();
    let result = repository::student_enrollment(
        &pool,
        id,
        -904,
        -903,
        2026,
        Some("batch01_uni".into()),
        "batch01_college".into(),
    )
    .await;
    // Roll back even when the query fails, preserving fixture isolation.
    let stored = if let Ok(ref row) = result {
        sqlx::query_scalar::<_, i32>("SELECT college_id FROM student_enrollments WHERE id=$1")
            .bind(row.enrollment_id)
            .fetch_optional(&pool)
            .await
            .ok()
            .flatten()
    } else {
        None
    };
    sqlx::query("ROLLBACK").execute(&pool).await.unwrap();
    let result = result.expect("enrollment query must succeed");
    assert_eq!(result.result, "CREATED");
    assert_eq!(stored, Some(-901));
}
