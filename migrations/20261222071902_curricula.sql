CREATE TYPE  curriculum_status AS ENUM ('draft','published','retired');

CREATE TABLE curricula (
    id INTEGER NOT NULL GENERATED ALWAYS AS IDENTITY PRIMARY KEY , 
    program_id INTEGER NOT NULL REFERENCES programs(id) ON DELETE RESTRICT ,
    version SMALLINT NOT NULL CHECK (version>0),
    effective_year SMALLINT NOT NULL CHECK (effective_year >0),
    status curriculum_status NOT NULL DEFAULT 'draft',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(program_id,version))
