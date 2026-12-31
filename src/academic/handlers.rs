use super::dto::{DepartmentInput, ProgramsInput, Sectionsid, StudentInput,SectionMemeber};

use super::service::{
    AcademicError, CollegeResponse, DepartmentsResponse, ProgramsResponse, Sections,MemberShip,
    StudentResponse,AcademicProfile, get_college, service_departments, service_enrollments, service_programs,
    service_sections,service_section_membership,serive_profiles,SubjectsResponse,service_subjects,TimetableWeeklyResponse,service_timeweekly
    ,service_timedaily,TimetableTodayResponse
};
use axum::{
    Json,
    extract::{Extension, Path, State},
    http::StatusCode,
};
use serde_json::json;
use sqlx::{PgPool, Result};
use tokio::io::ReadBuf;

pub async fn go_college(
    State(pool): State<PgPool>,
) -> Result<Json<Vec<CollegeResponse>>, StatusCode> {
    match get_college(&pool).await {
        Ok(colleges) => Ok(Json(colleges)),

        Err(AcademicError::Database(error)) => {
            tracing::error!("Database error: {}", error);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }

        Err(AcademicError::TaskError(error)) => {
            tracing::error!("Task error: {}", error);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

pub async fn go_department(
    State(pool): State<PgPool>,
    Path(payload): Path<DepartmentInput>,
) -> Result<Json<Vec<DepartmentsResponse>>, StatusCode> {
    match service_departments(&pool, &payload).await {
        Ok(departments) => Ok(Json(departments)),

        Err(AcademicError::Database(error)) => {
            tracing::error!("Database error: {}", error);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }

        Err(AcademicError::TaskError(error)) => {
            tracing::error!("Task error: {}", error);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

pub async fn go_programs(
    State(pool): State<PgPool>,
    Path(payload): Path<ProgramsInput>,
) -> Result<Json<Vec<ProgramsResponse>>, StatusCode> {
    match service_programs(&pool, &payload).await {
        Ok(programs) => Ok(Json(programs)),
        Err(AcademicError::Database(error)) => {
            tracing::error!("Database error: {}", error);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }

        Err(AcademicError::TaskError(error)) => {
            tracing::error!("Task error: {}", error);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

pub async fn go_students(
    State(pool): State<PgPool>,
    Json(payload): Json<StudentInput>,
) -> Result<Json<StudentResponse>, StatusCode> {
    match service_enrollments(&pool, payload).await {
        Ok(result) => Ok(Json(result)),
        Err(AcademicError::Database(error)) => {
            tracing::error!("Database error: {}", error);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }

        Err(AcademicError::TaskError(error)) => {
            tracing::error!("Task error: {}", error);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

pub async fn go_sections(
    State(pool): State<PgPool>,
    Json(payload): Json<Sectionsid>,
) -> Result<Json<Vec<Sections>>, StatusCode> {
    match service_sections(&pool, &payload).await {
        Ok(result) => Ok(Json(result)),
        Err(AcademicError::Database(error)) => {
            tracing::error!("Database error: {}", error);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }

        Err(AcademicError::TaskError(error)) => {
            tracing::error!("Task error: {}", error);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

pub async fn go_membership(
    State(pool) : State<PgPool>,
    Json(payload) : Json<SectionMemeber>,
) -> Result<Json<MemberShip>,StatusCode>{
    match service_section_membership(&pool, &payload).await{
        Ok(result) => Ok(Json(result)),
        Err(AcademicError::Database(error)) => {
            tracing::error!("Database error: {}", error);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }

        Err(AcademicError::TaskError(error)) => {
            tracing::error!("Task error: {}", error);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

pub async fn go_profile(
    State(pool): State<PgPool>,
    Path(enrollment_id) : Path<i32>,
)-> Result<Json<AcademicProfile>,StatusCode>{
    match serive_profiles(&pool, enrollment_id).await{
        Ok(result) => Ok(Json(result)),
        Err(AcademicError::Database(error)) => {
            tracing::error!("Database error: {}", error);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }

        Err(AcademicError::TaskError(error)) => {
            tracing::error!("Task error: {}", error);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

pub async fn go_subjects(State(pool) : State<PgPool>,Path(enrollment_id) : Path<i32>) -> Result<Json<Vec<SubjectsResponse>>,StatusCode>{
    match service_subjects(&pool, enrollment_id).await{
        Ok(result) => Ok(Json(result)),
        Err(AcademicError::Database(error)) => {
            tracing::error!("Database error: {}", error);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }

        Err(AcademicError::TaskError(error)) => {
            tracing::error!("Task error: {}", error);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
        
    }
}

pub async fn go_timeweek(State(pool) : State<PgPool>,Path(enrollment_id) : Path<i32>) -> Result<Json<Vec<TimetableWeeklyResponse>>,StatusCode>{
    match service_timeweekly(&pool, enrollment_id).await{
        Ok(result) => Ok(Json(result)),
        Err(AcademicError::Database(error)) => {
            tracing::error!("Database error: {}", error);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }

        Err(AcademicError::TaskError(error)) => {
            tracing::error!("Task error: {}", error);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

pub async fn go_timedaily(State(pool) : State<PgPool>,Path(enrollment_id) : Path<i32>) -> Result<Json<Vec<TimetableTodayResponse>>,StatusCode>{
    match service_timedaily(&pool, enrollment_id).await{
        Ok(result) => Ok(Json(result)),
        Err(AcademicError::Database(error)) => {
            tracing::error!("Database error: {}", error);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }

        Err(AcademicError::TaskError(error)) => {
            tracing::error!("Task error: {}", error);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

