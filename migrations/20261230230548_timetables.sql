CREATE TYPE lecture_species AS ENUM('Theory','Practical','Tutorial');

CREATE TABLE timetable(
    id INTEGER GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
   section_id INTEGER NOT NULL REFERENCES sections(id) ON DELETE RESTRICT,
   semester_subject_id INTEGER NOT NULL REFERENCES semester_subjects(id) ON DELETE RESTRICT,
   day_of_week  SMALLINT NOT NULL CHECK (day_of_week BETWEEN 1 AND 7),
   start_time TIME NOT NULL,
   end_time TIME NOT NULL CHECK(end_time>start_time),
   room_number VARCHAR(20) NOT NULL,
   lecture_type lecture_species NOT NULL,
   created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
   modified_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
   UNIQUE(section_id,day_of_week,start_time))
