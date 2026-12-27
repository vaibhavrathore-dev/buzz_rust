CREATE TYPE enrollments_status   AS ENUM('enrolled','graduated','passout','withdrawn');
CREATE TABLE student_enrollments (
    id INTEGER GENERATED ALWAYS AS IDENTITY PRIMARY KEY ,
    student_id UUID NOT NULL REFERENCES students(id) ON DELETE RESTRICT,
    college_id INTEGER NOT NULL REFERENCES colleges(id) ON DELETE RESTRICT,
    curriculum_id INTEGER NOT NULL REFERENCES curricula(id) ON DELETE RESTRICT,
    uni_roll_no VARCHAR(30) NOT NULL,
    college_roll_no  VARCHAR(30) NOT NULL ,
    batch_year SMALLINT NOT NULL CHECK(batch_year > 0),
    status enrollments_status  NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(college_id,uni_roll_no),
    UNIQUE (college_id,college_roll_no));

