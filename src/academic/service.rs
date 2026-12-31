use super::dto::{DepartmentInput, ProgramsInput, Sectionsid, StudentInput,SectionMemeber};
use rust_decimal::Decimal;
use super::repository::{
    College, Departments, Programs, SectionID,SectionMembership,AcademicProfiles,get_academics, colleges, get_departments, get_programs,get_memeberid,
    get_sections, student_enrollment,Subjects,get_subjects,TimetableWeekly,get_timetable_weekly,get_timetable_daily,TimetableToday
};
use sqlx::PgPool;
use chrono::NaiveTime;

#[derive(serde::Serialize)]
pub struct CollegeResponse {
    pub id: i32,
    pub name: String,
    pub abbreviation: String,
    pub accreditation: String,
    pub location: String,
    pub category: String,
}

#[derive(serde::Serialize)]
pub struct DepartmentsResponse {
    pub id: i32,
    pub name: String,
}

#[derive(serde::Serialize)]
pub struct ProgramsResponse {
    pub id: i32,
    pub program_name: String,
    pub abbreviation: String,
    pub total_duration_months: i16,
    pub total_semesters: i16,
}

#[derive(serde::Serialize)]
pub struct StudentResponse {
    pub result: String,
    pub enrollment_id: Option<i32>,
}

#[derive(serde::Serialize)]
pub struct Sections {
    pub section_id: i32,
    pub section_name: String,
}

#[derive(serde::Serialize)]
pub struct MemberShip{
    pub membership_id : i32,
    pub section_id : i32,
    pub message : String,
}

#[derive(serde::Serialize)]
pub struct AcademicProfile{
    pub id : i32,
    pub student_name : String,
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

#[derive(serde::Serialize)]
pub struct SubjectsResponse{
    pub subject_name: String,
    pub abbreviation: String,
    pub subject_code: String,
    pub credits: Decimal,
    pub subject_type: String,
    pub internal_marks: Option<i16>,
    pub external_marks: Option<i16>,
}

#[derive(serde::Serialize)]
pub struct TimetableWeeklyResponse {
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

 #[derive(serde::Serialize)]
 pub struct TimetableTodayResponse {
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


#[derive(Debug)]
pub enum AcademicError {
    Database(sqlx::Error),
    TaskError(tokio::task::JoinError),
}

pub async fn get_college(pool: &PgPool) -> Result<Vec<CollegeResponse>, AcademicError> {
    let college: Vec<College> = colleges(pool).await.map_err(AcademicError::Database)?;
    let result = college
        .into_iter()
        .map(|c| CollegeResponse {
            id: c.id,
            name: c.name,
            abbreviation: c.abbreviation,
            accreditation: c.accreditation,
            location: c.location,
            category: c.category,
        })
        .collect::<Vec<CollegeResponse>>();
    Ok(result)
}

pub async fn service_departments(
    pool: &PgPool,
    payload: &DepartmentInput,
) -> Result<Vec<DepartmentsResponse>, AcademicError> {
    let departments: Vec<Departments> = get_departments(pool, payload.college_id)
        .await
        .map_err(AcademicError::Database)?;
    let result = departments
        .into_iter()
        .map(|d| DepartmentsResponse {
            id: d.id,
            name: d.name,
        })
        .collect::<Vec<DepartmentsResponse>>();
    Ok(result)
}

pub async fn service_programs(
    pool: &PgPool,
    payload: &ProgramsInput,
) -> Result<Vec<ProgramsResponse>, AcademicError> {
    let programs = get_programs(pool, payload.cd_id)
        .await
        .map_err(AcademicError::Database)?;
    let result = programs
        .into_iter()
        .map(|p| ProgramsResponse {
            id: p.id,
            program_name: p.program_name,
            abbreviation: p.abbreviation,
            total_duration_months: p.total_duration_months,
            total_semesters: p.total_semesters,
        })
        .collect::<Vec<ProgramsResponse>>();
    Ok(result)
}

pub async fn service_enrollments(
    pool: &PgPool,
    payload: StudentInput,
) -> Result<StudentResponse, AcademicError> {
    let profile = student_enrollment(
        pool,
        payload.student_id,
        payload.program_id,
        payload.college_d_id,
        payload.batch_year,
        payload.uni_roll_no,
        payload.college_roll_no,
    )
    .await
    .map_err(AcademicError::Database)?;
    let result = StudentResponse {
        result: profile.result,
        enrollment_id: profile.enrollment_id,
    };
    Ok(result)
}

pub async fn service_sections(
    pool: &PgPool,
    payload: &Sectionsid,
) -> Result<Vec<Sections>, AcademicError> {
    let sections = get_sections(pool, payload.enrollment_id, payload.semester)
        .await
        .map_err(AcademicError::Database)?;
    let result = sections
        .into_iter()
        .map(|s| Sections {
            section_id: s.id,
            section_name: s.sections,
        })
        .collect::<Vec<Sections>>();
    Ok(result)
}

pub async fn service_section_membership(pool : &PgPool,payload: &SectionMemeber) -> Result<MemberShip,AcademicError>{
    let membership = get_memeberid(pool, payload.enrollment_id, payload.section_id).await.map_err(AcademicError::Database)?;
    let result = MemberShip{
        membership_id : membership.id,
        section_id : membership.section_id,
        message : "Section joined successfully".to_string(),
        
    };
    Ok(result)
}

pub async fn serive_profiles(pool : &PgPool,enrollment_id : i32) -> Result<AcademicProfile,AcademicError>{
    let profile = get_academics(pool, enrollment_id).await.map_err(AcademicError::Database)?;
    let result = AcademicProfile{
        id : profile.id,
        student_name:profile.full_name,
        college_name:profile.college_name,
        department_name:profile.department_name,
        program_name:profile.program_name,
        college_roll_no:profile.college_roll_no,
        uni_roll_no:profile.uni_roll_no,
        section:profile.section,
        semester:profile.semester,
        academic_term:profile.academic_term,
        batch_year:profile.batch_year,
        
    };
    Ok(result)
}

pub async fn service_subjects(pool:&PgPool,enrollment_id:i32) -> Result<Vec<SubjectsResponse>,AcademicError>{
    let subjects = get_subjects(pool, enrollment_id).await.map_err(AcademicError::Database)?;
    let result = subjects.into_iter().map(|sb| SubjectsResponse{
        subject_name:sb.subject_name,
        abbreviation:sb.abbreviation,
        subject_code:sb.subject_code,
        subject_type:sb.subject_types,
        credits:sb.credits,
        internal_marks:sb.internal_marks,
        external_marks:sb.external_marks,
        
        
    }).collect::<Vec<SubjectsResponse>>();
    Ok(result)
}

pub async fn service_timeweekly(pool : &PgPool,enrollment_id : i32) -> Result<Vec<TimetableWeeklyResponse>,AcademicError>{
    let timetable = get_timetable_weekly(pool, enrollment_id).await.map_err(AcademicError::Database)?;
    let result = timetable.into_iter().map(|tm| TimetableWeeklyResponse{
       day_of_week : tm.day_of_week,
      lecture_number:tm.lecture_number,
        subject_name:tm.subject_name,
        abbreviation:tm.abbreviation,
        subject_code:tm.subject_code,
        lecture_type:tm.lecture_type,
        room_number:tm.room_number,
        start_time:tm.start_time,
        end_time:tm.end_time,
    }).collect::<Vec<TimetableWeeklyResponse>>();
    Ok(result)
}

pub async fn service_timedaily(pool : &PgPool,enrollment_id : i32) -> Result<Vec<TimetableTodayResponse>,AcademicError>{
    let timetable = get_timetable_daily(pool, enrollment_id).await.map_err(AcademicError::Database)?;
    let result = timetable.into_iter().map(|tm| TimetableTodayResponse{
       day_of_week : tm.day_of_week,
      lecture_number:tm.lecture_number,
        subject_name:tm.subject_name,
        abbreviation:tm.abbreviation,
        subject_code:tm.subject_code,
        lecture_type:tm.lecture_type,
        room_number:tm.room_number,
        start_time:tm.start_time,
        end_time:tm.end_time,
    }).collect::<Vec<TimetableTodayResponse>>();
    Ok(result)
}