use serde::Deserialize;
use uuid::Uuid;

#[derive(Deserialize)]
pub struct DepartmentInput {
    pub college_id: i32,
}

#[derive(Deserialize)]
pub struct ProgramsInput {
    pub cd_id: i32,
}

#[derive(Deserialize)]
pub struct StudentInput {
    pub student_id: Uuid,
    pub program_id: i32,
    pub college_d_id: i32,
    pub uni_roll_no: Option<String>,
    pub college_roll_no: String,
    pub batch_year: i32,
}

#[derive(Deserialize)]
pub struct Sectionsid {
    pub enrollment_id: i32,
    pub semester: i16,
}

#[derive(Deserialize)]
pub struct SectionMemeber{
    pub enrollment_id : i32,
    pub section_id : i32,
}