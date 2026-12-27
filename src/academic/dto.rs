use serde::Deserialize;

#[derive(Deserialize)]
pub struct DepartmentInput {
    pub college_id: i32,
}

#[derive(Deserialize)]
pub struct ProgramsInput{
    pub cd_id : i32,
}