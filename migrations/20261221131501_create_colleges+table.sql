CREATE TYPE college_category AS ENUM ('PUBLIC','PRIVATE','CONSULTANT');

CREATE TABLE colleges( id INTEGER GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    name TEXT NOT NULL,
    abbreviation VARCHAR(10) NULL ,
    accreditation  TEXT NULL ,
    location TEXT NOT NULL,
    category college_category NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    modified_at TIMESTAMPTZ  NULL,
    CONSTRAINT unique_college_location UNIQUE(name , location))