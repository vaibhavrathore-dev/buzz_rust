-- Add migration script here
CREATE TYPE user_role AS ENUM (
    'unassigned',
    'student',
    'teacher',
    'college_admin',
    'super_admin'
);

ALTER TABLE users
ADD COLUMN role user_role NOT NULL DEFAULT 'unassigned';