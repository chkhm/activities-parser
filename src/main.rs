mod db;
mod parser;
mod stats;

use std::env;
use std::process;

#[tokio::main]
async fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("Usage: {} <activities-file>", args[0]);
        process::exit(1);
    }
    let file_path = &args[1];

    let activities = match parser::parse_activities(file_path) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("Error parsing activities file: {e}");
            process::exit(1);
        }
    };

    let new_activities = match db::store_activities(&activities).await {
        Ok(n) => n,
        Err(e) => {
            eprintln!("Error storing activities: {e}");
            process::exit(1);
        }
    };

    let output = stats::Stats {
        total_activities: stats::count_activities(&activities),
        new_activities,
        activities_by_type: stats::count_activities_by_type(&activities),
        duration_by_type: stats::duration_by_type(&activities),
        distance_by_type: stats::distance_by_type(&activities),
    };

    match serde_json::to_string_pretty(&output) {
        Ok(json) => println!("{json}"),
        Err(e) => {
            eprintln!("Error serializing statistics: {e}");
            process::exit(1);
        }
    }
}
