-- Create the owners table (owner/profile information)
CREATE TABLE IF NOT EXISTS owners (
    owner_id                        BIGINT PRIMARY KEY,
    owner_display_name              TEXT NOT NULL,
    owner_full_name                 TEXT NOT NULL,
    owner_profile_image_url_small   TEXT NOT NULL,
    owner_profile_image_url_medium  TEXT NOT NULL,
    owner_profile_image_url_large   TEXT NOT NULL
);

-- Create the activities table
CREATE TABLE IF NOT EXISTS activities (
    activity_id          BIGINT PRIMARY KEY,
    owner_id             BIGINT NOT NULL REFERENCES owners (owner_id),
    activity_name        TEXT NOT NULL,
    start_time_local     TIMESTAMP NOT NULL,
    start_time_gmt       TIMESTAMP NOT NULL,
    activity_type        TEXT NOT NULL,
    distance             DOUBLE PRECISION NOT NULL,
    duration             DOUBLE PRECISION NOT NULL,
    elapsed_duration     DOUBLE PRECISION NOT NULL,
    moving_duration      DOUBLE PRECISION NOT NULL,
    elevation_gain       DOUBLE PRECISION,
    elevation_loss       DOUBLE PRECISION,
    average_speed        DOUBLE PRECISION NOT NULL,
    max_speed            DOUBLE PRECISION,
    average_hr           DOUBLE PRECISION NOT NULL,
    max_hr               DOUBLE PRECISION NOT NULL,
    calories             DOUBLE PRECISION NOT NULL,
    bmr_calories         DOUBLE PRECISION NOT NULL,
    steps                INTEGER,
    avg_running_cadence_in_steps_per_minute  DOUBLE PRECISION,
    max_running_cadence_in_steps_per_minute  DOUBLE PRECISION,
    start_latitude       DOUBLE PRECISION,
    start_longitude      DOUBLE PRECISION,
    has_polyline         BOOLEAN NOT NULL,
    has_images           BOOLEAN NOT NULL
);

-- Index on activity_type for statistics queries (GROUP BY activity_type)
CREATE INDEX IF NOT EXISTS idx_activities_activity_type
    ON activities (activity_type);

-- Index on owner_id for join lookups
CREATE INDEX IF NOT EXISTS idx_activities_owner_id
    ON activities (owner_id);

-- Index on start_time_local for time-range queries and ordering
CREATE INDEX IF NOT EXISTS idx_activities_start_time_local
    ON activities (start_time_local);
