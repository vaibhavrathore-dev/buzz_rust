SET LOCAL lock_timeout ='5s';
ALTER TABLE sections_memberships
ADD COLUMN left_at TIMESTAMPTZ ,
DROP CONSTRAINT sections_memberships_section_id_student_enrollment_id_key,
ADD CONSTRAINT section_memberships_left_check CHECK(left_at IS NULL OR left_at >= joined_at);
CREATE UNIQUE INDEX unique_active_membership
ON sections_memberships (student_enrollment_id)
WHERE left_at IS NULL;