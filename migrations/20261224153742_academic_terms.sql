CREATE TABLE academic_departments(
    id INTEGER NOT NULL GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    college_id INTEGER NOT NULL REFERENCES colleges(id) ON DELETE RESTRICT,
    term_name VARCHAR(50) NOT NULL,
    start_date DATE NOT NULL,
    end_date  DATE NOT NULL CHECK (end_date > start_date),
    UNIQUE (college_id,term_name))
