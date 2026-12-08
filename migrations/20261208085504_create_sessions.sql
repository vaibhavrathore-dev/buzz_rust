CREATE TABLE create_sessions(id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL,
    token_hash BYTEA UNIQUE NOT NULL ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    revoked_at TIMESTAMPTZ NULL,
    CONSTRAINT fk_session_user
    FOREIGN KEY(user_id)
    REFERENCES users(id)
    ON DELETE CASCADE);
