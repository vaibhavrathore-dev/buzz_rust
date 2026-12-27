CREATE TABLE sections(
    id INTEGER GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    semester_id INTEGER NOT NULL REFERENCES semesters(id) ON DELETE RESTRICT,
    academic_term_id INTEGER NOT NULL REFERENCES academic_departments(id) ON DELETE RESTRICT ,
    sections VARCHAR(20) NOT NULL ,
    UNIQUE(id,semester_id,academic_term_id))