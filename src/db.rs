use chrono::NaiveDateTime;
use sqlx::PgPool;

use crate::parser::RawActivity;

const GARMIN_DATETIME_FORMAT: &str = "%Y-%m-%d %H:%M:%S";

pub async fn store_activities(activities: &[RawActivity]) -> Result<u64, Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();
    let database_url = std::env::var("DATABASE_URL")?;
    let pool = PgPool::connect(&database_url).await?;

    sqlx::migrate!().run(&pool).await?;

    let mut inserted = 0u64;
    for activity in activities {
        insert_owner(&pool, activity).await?;

        let result = insert_activity(&pool, activity).await?;
        inserted += result.rows_affected();
    }

    Ok(inserted)
}

async fn insert_owner(pool: &PgPool, activity: &RawActivity) -> Result<sqlx::postgres::PgQueryResult, sqlx::Error> {
    sqlx::query(
        "INSERT INTO owners (owner_id, owner_display_name, owner_full_name,
         owner_profile_image_url_small, owner_profile_image_url_medium, owner_profile_image_url_large)
         VALUES ($1, $2, $3, $4, $5, $6)
         ON CONFLICT (owner_id) DO NOTHING"
    )
    .bind(activity.owner_id)
    .bind(&activity.owner_display_name)
    .bind(&activity.owner_full_name)
    .bind(&activity.owner_profile_image_url_small)
    .bind(&activity.owner_profile_image_url_medium)
    .bind(&activity.owner_profile_image_url_large)
    .execute(pool)
    .await
}

async fn insert_activity(pool: &PgPool, activity: &RawActivity) -> Result<sqlx::postgres::PgQueryResult, sqlx::Error> {
    let start_local = NaiveDateTime::parse_from_str(&activity.start_time_local, GARMIN_DATETIME_FORMAT)
        .map_err(|e| sqlx::Error::Protocol(format!("Invalid start_time_local timestamp: {e}")))?;
    let start_gmt = NaiveDateTime::parse_from_str(&activity.start_time_gmt, GARMIN_DATETIME_FORMAT)
        .map_err(|e| sqlx::Error::Protocol(format!("Invalid start_time_gmt timestamp: {e}")))?;

    sqlx::query(
        "INSERT INTO activities (activity_id, owner_id, activity_name, start_time_local, start_time_gmt,
         activity_type, distance, duration, elapsed_duration, moving_duration,
         elevation_gain, elevation_loss, average_speed, max_speed,
         average_hr, max_hr, calories, bmr_calories, steps,
         avg_running_cadence_in_steps_per_minute, max_running_cadence_in_steps_per_minute,
         start_latitude, start_longitude, has_polyline, has_images)
         VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14,$15,$16,$17,$18,$19,$20,$21,$22,$23,$24,$25)
         ON CONFLICT (activity_id) DO NOTHING"
    )
    .bind(activity.activity_id)
    .bind(activity.owner_id)
    .bind(&activity.activity_name)
    .bind(start_local)
    .bind(start_gmt)
    .bind(&activity.activity_type.type_key)
    .bind(activity.distance)
    .bind(activity.duration)
    .bind(activity.elapsed_duration)
    .bind(activity.moving_duration)
    .bind(activity.elevation_gain)
    .bind(activity.elevation_loss)
    .bind(activity.average_speed)
    .bind(activity.max_speed)
    .bind(activity.average_hr)
    .bind(activity.max_hr)
    .bind(activity.calories)
    .bind(activity.bmr_calories)
    .bind(activity.steps)
    .bind(activity.average_running_cadence_in_steps_per_minute)
    .bind(activity.max_running_cadence_in_steps_per_minute)
    .bind(activity.start_latitude)
    .bind(activity.start_longitude)
    .bind(activity.has_polyline)
    .bind(activity.has_images)
    .execute(pool)
    .await
}
