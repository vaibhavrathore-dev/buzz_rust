CREATE TABLE sections_memberships(
    id INTEGER GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    section_id INTEGER NOT NULL REFERENCES sections(id) ON DELETE RESTRICT,
    student_enrollment_id INTEGER NOT NULL REFERENCES student_enrollments(id) ON DELETE RESTRICT,
    joined_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(section_id , student_enrollment_id));