    CREATE TABLE teacher_departments(
        teacher_id UUID NOT NULL  REFERENCES teachers(teacher_id) ON DELETE RESTRICT,
        college_d_id INTEGER NOT NULL REFERENCES college_departments(id) ON DELETE CASCADE ,
        designation TEXT NOT NULL ,
        responsiblity TEXT NULL,
        PRIMARY KEY(teacher_id,college_d_id))