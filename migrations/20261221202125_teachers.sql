CREATE TABLE teachers(
    teacher_id UUID PRIMARY KEY REFERENCES users(id),
    created_at  TIMESTAMPTZ DEFAULT NOW()  NOT NULL)