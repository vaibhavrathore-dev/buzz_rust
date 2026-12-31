use sqlx::PgPool;
use rust_decimal::Decimal;
use uuid::Uuid;
use chrono::NaiveTime;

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

#[derive(sqlx::FromRow)]
pub struct SectionMembership{
    pub id : i32,
    pub section_id : i32,
}

#[derive(sqlx::FromRow)]
pub struct AcademicProfiles{
    pub id : i32,
    pub full_name : String,
    pub college_name : String,
    pub department_name : String,
    pub program_name : String,
    pub batch_year : i16,
    pub semester : i16,
    pub section : String,
    pub academic_term : String,
    pub uni_roll_no : String,
    pub college_roll_no : String,
    
}

#[derive(sqlx::FromRow)]
pub struct Subjects{
    pub subject_name: String,
    pub abbreviation: String,
    pub subject_code: String,
    pub credits: Decimal,
    pub subject_types: String,
    pub internal_marks: Option<i16>,
    pub external_marks: Option<i16>,
}

#[derive(sqlx::FromRow)]
pub struct TimetableWeekly {
    pub day_of_week: i16,
    pub lecture_number: i64,
   pub subject_name: String,
     pub abbreviation: String,
     pub subject_code: String,
     pub start_time: NaiveTime,
     pub end_time : NaiveTime,
     pub room_number: String,
     pub lecture_type: String,
 }

 #[derive(sqlx::FromRow)]
 pub struct TimetableToday {
     pub day_of_week: i16,
     pub lecture_number: i64,
    pub subject_name: String,
      pub abbreviation: String,
      pub subject_code: String,
      pub start_time: NaiveTime,
      pub end_time : NaiveTime,
      pub room_number: String,
      pub lecture_type: String,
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

pub async fn get_memeberid(
    pool : &PgPool,
    enrollment_id : i32,
    section_id : i32,
) -> Result<SectionMembership,sqlx::Error>{
    let membership = sqlx::query_as::<_,SectionMembership>(
        "INSERT INTO sections_memberships(student_enrollment_id ,
        section_id) VALUES ($1,$2) RETURNING id , section_id"
    )
    .bind(enrollment_id)
    .bind(section_id)
    .fetch_one(pool)
    .await?;
    Ok(membership)
}



pub async fn get_academics(
    pool : &PgPool,
    enrollment_id : i32,
) -> Result<AcademicProfiles,sqlx::Error>{
    let profile = sqlx::query_as::<_,AcademicProfiles>(
        "SELECT se.id, u.full_name,c.name AS college_name
        ,d.name AS department_name ,p.program_name,se.batch_year,sm.semester_number AS semester ,secc.sections AS section ,ac.term_name AS academic_term
        ,se.uni_roll_no,se.college_roll_no
        FROM student_enrollments se JOIN colleges c ON se.college_id = c.id JOIN curricula cu ON se.curriculum_id= cu.id JOIN programs p ON  cu.program_id = p.id
        JOIN college_departments cd ON p.college_d_id = cd.id JOIN departments d ON cd.department_id=d.id JOIN sections_memberships sec ON se.id = sec.student_enrollment_id
         JOIN sections secc ON sec.section_id=secc.id JOIN users u ON se.student_id = u.id JOIN academic_terms ac
        ON secc.academic_term_id = ac.id JOIN semesters sm ON secc.semester_id = sm.id 
        WHERE se.id = $1 AND sec.left_at IS NULL"
    )
    .bind(enrollment_id)
    .fetch_one(pool)
    .await?;
    Ok(profile)
    
}


pub async fn get_subjects(pool:&PgPool,enrollment_id : i32) -> Result<Vec<Subjects>,sqlx::Error>{
    let subjects = sqlx::query_as::<_,Subjects>(
        "SELECT su.subject_name,su.abbreviation,se.subject_code,se.credits,se.subject_type::text as subject_types,se.internal_marks,se.external_marks
        FROM student_enrollments st JOIN sections_memberships sec ON st.id = sec.student_enrollment_id JOIN sections ss ON sec.section_id = ss.id
        JOIN semester_subjects se ON se.semester_id = ss.semester_id JOIN subjects su ON se.subject_id= su.id WHERE st.id=$1 AND sec.left_at IS NULL"
    )
    .bind(enrollment_id)
    .fetch_all(pool)
    .await?;
    Ok(subjects)
}



 pub async fn get_timetable_weekly(pool : &PgPool,enrollment_id : i32) -> Result<Vec<TimetableWeekly>,sqlx::Error>{
     let schedule = sqlx::query_as::<_,TimetableWeekly>(
         "SELECT
             t.day_of_week,
             sb.subject_name,
             sb.abbreviation,
             smb.subject_code,
             t.start_time,
             t.end_time,
             t.room_number,
             t.lecture_type::text AS lecture_type,
             ROW_NUMBER() OVER (
                 PARTITION BY t.section_id, t.day_of_week
                 ORDER BY t.start_time, t.id
             ) AS lecture_number
         FROM student_enrollments st
         JOIN sections_memberships stm
             ON stm.student_enrollment_id = st.id
         JOIN timetable t
             ON t.section_id = stm.section_id
         JOIN semester_subjects smb
             ON t.semester_subject_id = smb.id
         JOIN subjects sb
             ON smb.subject_id = sb.id
         WHERE st.id = $1
             AND stm.left_at IS NULL
         ORDER BY t.day_of_week, t.start_time, t.id"
     )
    .bind(enrollment_id)
    .fetch_all(pool)
    .await?;
     Ok(schedule)
 }
 
 
  pub async fn get_timetable_daily(pool : &PgPool,enrollment_id : i32) -> Result<Vec<TimetableToday>,sqlx::Error>{
      let schedule = sqlx::query_as::<_,TimetableToday>(
          "SELECT
              t.day_of_week,
              sb.subject_name,
              sb.abbreviation,
              smb.subject_code,
              t.start_time,
              t.end_time,
              t.room_number,
              t.lecture_type::text AS lecture_type,
              ROW_NUMBER() OVER (
                  PARTITION BY t.section_id, t.day_of_week
                  ORDER BY t.start_time, t.id
              ) AS lecture_number
          FROM student_enrollments st
          JOIN sections_memberships stm
              ON stm.student_enrollment_id = st.id
          JOIN timetable t
              ON t.section_id = stm.section_id
          JOIN semester_subjects smb
              ON t.semester_subject_id = smb.id
          JOIN subjects sb
              ON smb.subject_id = sb.id
          WHERE st.id = $1
              AND stm.left_at IS NULL
              AND t.day_of_week = EXTRACT(
                  ISODOW FROM NOW() AT TIME ZONE 'Asia/Kolkata'
              )::SMALLINT
          ORDER BY t.day_of_week, t.start_time, t.id"
      )
     .bind(enrollment_id)
     .fetch_all(pool)
     .await?;
      Ok(schedule)
  }