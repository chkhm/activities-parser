use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActivityType {
    pub type_key: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RawActivity {
    pub activity_id: i64,
    pub activity_name: String,
    pub start_time_local: String,
    #[serde(rename = "startTimeGMT")]
    pub start_time_gmt: String,
    pub activity_type: ActivityType,
    pub distance: f64,
    pub duration: f64,
    pub elapsed_duration: f64,
    pub moving_duration: f64,
    pub elevation_gain: Option<f64>,
    pub elevation_loss: Option<f64>,
    pub average_speed: f64,
    pub max_speed: Option<f64>,
    #[serde(rename = "averageHR")]
    pub average_hr: f64,
    #[serde(rename = "maxHR")]
    pub max_hr: f64,
    pub calories: f64,
    pub bmr_calories: f64,
    pub steps: Option<i32>,
    pub average_running_cadence_in_steps_per_minute: Option<f64>,
    pub max_running_cadence_in_steps_per_minute: Option<f64>,
    pub start_latitude: Option<f64>,
    pub start_longitude: Option<f64>,
    pub has_polyline: bool,
    pub has_images: bool,
    // Owner fields (extracted to owners table in db.rs)
    pub owner_id: i64,
    pub owner_display_name: String,
    pub owner_full_name: String,
    pub owner_profile_image_url_small: String,
    pub owner_profile_image_url_medium: String,
    pub owner_profile_image_url_large: String,
}

pub fn parse_activities(file_path: &str) -> Result<Vec<RawActivity>, Box<dyn std::error::Error>> {
    let content = std::fs::read_to_string(file_path)?;
    let activities: Vec<RawActivity> = serde_json::from_str(&content)?;
    Ok(activities)
}
