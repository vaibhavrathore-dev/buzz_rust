use sqlx::PgPool;
use uuid::Uuid;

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
pub struct Programs {
    pub id: i32,
    pub program_name: String,
    pub abbreviation: String,
    pub total_duration_months: i16,
    pub total_semesters: i16,
}

#[derive(sqlx::FromRow)]
pub struct StudentEnroll {
    pub result: String,
    pub enrollment_id: Option<i32>,
}

#[derive(sqlx::FromRow)]
pub struct SectionID {
    pub id: i32,
    pub sections: String,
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

pub async fn get_programs(pool: &PgPool, id: i32) -> Result<Vec<Programs>, sqlx::Error> {
    let programs = sqlx::query_as::<_, Programs>(
        "SELECT id,program_name,abbreviation,
        total_duration_months,total_semesters
        FROM programs WHERE college_d_id = $1",
    )
    .bind(id)
    .fetch_all(pool)
    .await?;
    Ok(programs)
}

pub async fn student_enrollment(
    pool: &PgPool,
    student_id: Uuid,
    program_id: i32,
    college_d_id: i32,
    batch_year: i32,
    uni_roll_no: Option<String>,
    college_roll_no: String,
) -> Result<StudentEnroll, sqlx::Error> {
    let student_enroll = sqlx::query_as::<_, StudentEnroll>(
        "WITH student_profile AS(
        SELECT id FROM students
        WHERE id = $1),
        curriculum AS(
        SELECT c.id,cd.college_id FROM curricula c
        JOIN programs p ON c.program_id = p.id
        JOIN college_departments cd ON cd.id = p.college_d_id
        WHERE c.program_id = $2
        AND p.college_d_id = $3
        AND c.effective_year <= $4
        AND c.status = 'published'
        ORDER BY c.effective_year DESC,
        c.version DESC
        LIMIT 1),
        created_enrollment AS(
        INSERT INTO student_enrollments
        ( student_id,college_id,curriculum_id,uni_roll_no,college_roll_no,batch_year,status )
        SELECT s.id,c.college_id,c.id,$5,$6,$4,'enrolled'::enrollments_status
        FROM student_profile s CROSS JOIN curriculum AS c RETURNING id)
        SELECT
        CASE
        WHEN NOT EXISTS (SELECT 1 FROM student_profile) THEN 'STUDENT_PROFILE_NOT_FOUND'
        WHEN NOT EXISTS (SELECT 1 FROM curriculum) THEN 'NO APPLICABLE CURRICULUM'
        WHEN EXISTS (SELECT 1 FROM created_enrollment) THEN 'CREATED'
        ELSE 'Error_Occured'
        END AS result,
        (SELECT id FROM created_enrollment) AS enrollment_id;
        ",
    )
    .bind(student_id)
    .bind(program_id)
    .bind(college_d_id)
    .bind(batch_year)
    .bind(uni_roll_no)
    .bind(college_roll_no)
    .fetch_one(pool)
    .await?;
    Ok(student_enroll)
}

pub async fn get_sections(
    pool: &PgPool,
    enrollment_id: i32,
    semester: i16,
) -> Result<Vec<SectionID>, sqlx::Error> {
    let sections = sqlx::query_as::<_, SectionID>(
        "SELECT s.id , s.sections FROM student_enrollments se 
        JOIN semesters sm ON se.curriculum_id=sm.curriculum_id
        JOIN sections s ON sm.id = s.semester_id WHERE 
       se.id=$1 AND sm.semester_number=$2 ",
    )
    .bind(enrollment_id)
    .bind(semester)
    .fetch_all(pool)
    .await?;
    Ok(sections)
}
