CREATE TABLE programs (
    id INTEGER NOT NULL GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    college_d_id INTEGER NOT NULL REFERENCES college_departments(id) ON DELETE RESTRICT,
    program_name TEXT NOT NULL ,
    abbreviation VARCHAR(20) NOT NULL,
    total_duration_months SMALLINT NOT NULL CHECK(total_duration_months > 0),
    total_semesters SMALLINT NOT NULL CHECK(total_semesters > 0 ) ,
    is_active BOOLEAN NOT NULL DEFAULT TRUE ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
   updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  UNIQUE(college_d_id,program_name) )