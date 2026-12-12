ALTER TABLE sessions ADD COLUMN expires_at TIMESTAMPTZ NOT NULL,
 DROP COLUMN updated_at,
 ADD CONSTRAINT check_expiry CHECK(expires_at > created_at);
