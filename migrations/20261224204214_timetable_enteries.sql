-- Add migration script here
CREATE TYPE lecture_type AS ENUM (
    'lecture',
    'practical',
    'tutorial'
);

CREATE TABLE timetable_entries (
    id INTEGER GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    teacher_assignment_id INTEGER NOT NULL
        REFERENCES teacher_assignments(id) ON DELETE RESTRICT,
    day_of_week SMALLINT NOT NULL CHECK(day_of_week BETWEEN 1 AND 7),
    start_time TIME NOT NULL,
    end_time TIME NOT NULL,
    building VARCHAR(30) NOT NULL,
    room_number VARCHAR(20) NOT NULL,
    lecture_type lecture_type NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CHECK(end_time > start_time),
    UNIQUE(teacher_assignment_id, day_of_week, start_time)
);