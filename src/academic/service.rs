use super::dto::{DepartmentInput,ProgramsInput};
use super::repository::{College, Departments, Programs,get_programs,colleges, get_departments};
use sqlx::PgPool;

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
pub struct ProgramsResponse{
    pub id : i32,
    pub program_name : String,
    pub abbreviation : String,
    pub total_duration_months : i16,
    pub total_semesters : i16,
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
    pool : &PgPool,
    payload: &ProgramsInput,
) -> Result<Vec<ProgramsResponse>,AcademicError>{
    let programs = get_programs(pool, payload.cd_id).
        await.
        map_err(AcademicError::Database)?;
    let result = programs.into_iter().map(|p| ProgramsResponse{
        id : p.id,
        program_name : p.program_name,
        abbreviation : p.abbreviation,
        total_duration_months:p.total_duration_months,
        total_semesters:p.total_semesters,
    }).collect::<Vec<ProgramsResponse>>();
    Ok(result)
}