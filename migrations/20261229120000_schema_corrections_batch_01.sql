SET LOCAL lock_timeout = '5s';

ALTER TABLE public.academic_departments RENAME TO academic_terms;
ALTER TABLE public.academic_terms ALTER COLUMN end_date DROP NOT NULL;

-- Enrollment college_id already references colleges(id) on the migration baseline.
ALTER TABLE public.semester_subjects
    ADD COLUMN internal_marks SMALLINT,
    ADD COLUMN external_marks SMALLINT,
    ADD CONSTRAINT internal_marks_check CHECK (internal_marks >= 0),
    ADD CONSTRAINT external_marks_check CHECK (external_marks >= 0);
-- Retain the existing sole semester_subjects_credits_check.

ALTER TABLE public.teachers ADD COLUMN verified_at TIMESTAMPTZ;
ALTER TABLE public.teachers
    DROP CONSTRAINT teachers_teacher_id_fkey,
    ADD CONSTRAINT teachers_teacher_id_fkey
        FOREIGN KEY (teacher_id) REFERENCES public.users(id) ON DELETE RESTRICT;
