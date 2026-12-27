use sqlx::PgPool;

#[derive(sqlx::FromRow)]
pub struct College {
    pub id: i32,
    pub name: String,
    pub abbreviation: String,
    pub accreditation: String,
    pub location: String,
    pub category: String,
}

#[derive(sqlx::FromRow)]
pub struct Departments {
    pub id: i32,
    pub name: String,
}

#[derive(sqlx::FromRow)]
pub struct Programs{
    pub id : i32,
    pub program_name : String,
    pub abbreviation : String,
    pub total_duration_months : i16,
    pub total_semesters : i16,
}

pub async fn colleges(pool: &PgPool) -> Result<Vec<College>, sqlx::Error> {
    let college =  sqlx::query_as::<_,College>("SELECT id,name,abbreviation,accreditation,location,category::TEXT AS category FROM colleges").fetch_all(pool).await?;
    Ok(college)
}

pub async fn get_departments(pool: &PgPool, id: i32) -> Result<Vec<Departments>, sqlx::Error> {
    let departments = sqlx::query_as::<_, Departments>(
        "SELECT d.name,cd.id AS id
        FROM college_departments cd JOIN departments d 
        ON cd.department_id=d.id 
        WHERE cd.college_id=$1",
    )
    .bind(id)
    .fetch_all(pool)
    .await?;
    Ok(departments)
}

pub async fn get_programs(pool:&PgPool,id:i32) -> Result<Vec<Programs>, sqlx::Error> {
    let programs = sqlx::query_as::<_,Programs>(
        "SELECT id,program_name,abbreviation,
        total_duration_months,total_semesters
        FROM programs WHERE college_d_id = $1"
    )
    .bind(id)
    .fetch_all(pool)
    .await?;
    Ok(programs)
}