use serde::Deserialize;
use std::collections::HashMap;
use std::env;
use std::process;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ActivityType {
    type_key: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawActivity {
    activity_id: i64,
    activity_name: String,
    start_time_local: String,
    #[serde(rename = "startTimeGMT")]
    start_time_gmt: String,
    activity_type: ActivityType,
    distance: f64,
    duration: f64,
    elapsed_duration: f64,
    moving_duration: f64,
    elevation_gain: Option<f64>,
    elevation_loss: Option<f64>,
    average_speed: f64,
    max_speed: Option<f64>,
    #[serde(rename = "averageHR")]
    average_hr: f64,
    #[serde(rename = "maxHR")]
    max_hr: f64,
    calories: f64,
    bmr_calories: f64,
    steps: Option<i32>,
    average_running_cadence_in_steps_per_minute: Option<f64>,
    max_running_cadence_in_steps_per_minute: Option<f64>,
    start_latitude: Option<f64>,
    start_longitude: Option<f64>,
    has_polyline: bool,
    has_images: bool,
    // Owner fields (extracted to owners table later)
    owner_id: i64,
    owner_display_name: String,
    owner_full_name: String,
    owner_profile_image_url_small: String,
    owner_profile_image_url_medium: String,
    owner_profile_image_url_large: String,
}

fn parse_activities(file_path: &str) -> Result<Vec<RawActivity>, Box<dyn std::error::Error>> {
    let content = std::fs::read_to_string(file_path)?;
    let activities: Vec<RawActivity> = serde_json::from_str(&content)?;
    Ok(activities)
}

fn count_activities(activities: &[RawActivity]) -> usize {
    activities.len()
}

fn count_activities_by_type(activities: &[RawActivity]) -> HashMap<&str, usize> {
    let mut counts = HashMap::new();
    for activity in activities {
        *counts.entry(activity.activity_type.type_key.as_str()).or_insert(0) += 1;
    }
    counts
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("Usage: {} <activities-file>", args[0]);
        process::exit(1);
    }
    let file_path = &args[1];

    let activities = match parse_activities(file_path) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("Error parsing activities file: {e}");
            process::exit(1);
        }
    };

    let total = count_activities(&activities);
    let by_type = count_activities_by_type(&activities);

    println!("Parsed {total} activities:");
    for (activity_type, count) in &by_type {
        println!("  {activity_type}: {count}");
    }
}
