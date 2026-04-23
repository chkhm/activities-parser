use std::collections::HashMap;

use serde::Serialize;

use crate::parser::RawActivity;

#[derive(Serialize)]
pub struct Stats<'a> {
    pub total_activities: usize,
    pub new_activities: u64,
    pub activities_by_type: HashMap<&'a str, usize>,
    pub duration_by_type: HashMap<&'a str, f64>,
    pub distance_by_type: HashMap<&'a str, f64>,
}

pub fn count_activities(activities: &[RawActivity]) -> usize {
    activities.len()
}

pub fn count_activities_by_type(activities: &[RawActivity]) -> HashMap<&str, usize> {
    let mut counts = HashMap::new();
    for activity in activities {
        *counts.entry(activity.activity_type.type_key.as_str()).or_insert(0) += 1;
    }
    counts
}

pub fn duration_by_type(activities: &[RawActivity]) -> HashMap<&str, f64> {
    let mut totals = HashMap::new();
    for activity in activities {
        *totals.entry(activity.activity_type.type_key.as_str()).or_insert(0.0) += activity.duration;
    }
    totals
}

pub fn distance_by_type(activities: &[RawActivity]) -> HashMap<&str, f64> {
    let mut totals = HashMap::new();
    for activity in activities {
        *totals.entry(activity.activity_type.type_key.as_str()).or_insert(0.0) += activity.distance;
    }
    totals
}
