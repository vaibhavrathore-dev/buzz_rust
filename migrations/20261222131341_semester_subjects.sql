CREATE TYPE subject_types AS ENUM('compulsory','elective');

CREATE TABLE semester_subjects (
    id INTEGER GENERATED ALWAYS AS IDENTITY PRIMARY KEY ,
    semester_id INTEGER NOT NULL REFERENCES semesters(id) ON DELETE RESTRICT,
    subject_id INTEGER NOT NULL REFERENCES subjects(id) ON DELETE RESTRICT,
    subject_code VARCHAR(15) NOT NULL ,
    credits NUMERIC(5,2) NOT NULL CHECK(credits >= 0),
    subject_type subject_types NOT NULL,
    UNIQUE (semester_id,subject_id));