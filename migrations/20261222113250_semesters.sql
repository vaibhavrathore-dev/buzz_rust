CREATE TABLE semesters(
    id INTEGER NOT NULL GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    curriculum_id INTEGER NOT NULL REFERENCES curricula(id) ON DELETE RESTRICT,
    semester_number SMALLINT NOT NULL CHECK (semester_number > 0),
    UNIQUE (curriculum_id , semester_number))