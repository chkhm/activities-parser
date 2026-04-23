# Activities Reader Rust Application

This application parses a JSON file containing sports activities exported from Garmin Connect. Each activity has a unique `activityId` and detailed statistics. The parsed data is stored in PostgreSQL for persistence and further analysis.

## Usage

```bash
activities-parser <input-file>
```

The input file must contain a JSON array of Garmin activity objects. See `activities.json` for an example.

## Features

### 1. Parsing

Parse the input file into Rust data structures using `serde` / `serde_json`. The file path is provided as a required command-line argument.

### 2. Database Storage

Store activities in a PostgreSQL database (see `postgres/docker-compose.yml` for setup).

#### Schema Design

The schema uses two tables to avoid repeating owner data across every activity row:

**`owners` table** — stores owner/profile information, keyed by `ownerId`:
- `ownerId` (primary key)
- `ownerDisplayName`
- `ownerFullName`
- `ownerProfileImageUrlSmall`
- `ownerProfileImageUrlMedium`
- `ownerProfileImageUrlLarge`

**`activities` table** — stores activity data with a foreign key to `owners`:
- `activityId` (primary key)
- `ownerId` (foreign key → `owners`)
- `activityName`
- `startTimeLocal`, `startTimeGMT`
- `activityType` (typeKey, e.g. "running", "cycling")
- `distance`, `duration`, `elapsedDuration`, `movingDuration`
- `elevationGain`, `elevationLoss`
- `averageSpeed`, `maxSpeed`
- `averageHR`, `maxHR`
- `calories`, `bmrCalories`
- `steps`
- `averageRunningCadenceInStepsPerMinute`, `maxRunningCadenceInStepsPerMinute`
- `startLatitude`, `startLongitude`
- `hasPolyline`, `hasImages`

Repetitive fields (user roles, privacy settings, permissions) are intentionally excluded to keep the schema clean.

#### Deduplication

New activities are inserted using `INSERT ... ON CONFLICT (activityId) DO NOTHING`, letting PostgreSQL handle deduplication in a single operation without a separate existence check.

#### Future: Upsert Mode

A future version will add a command-line flag (e.g. `--upsert`) that changes the insert behavior to `INSERT ... ON CONFLICT (activityId) DO UPDATE`, overwriting existing entries with the latest data from the input file.

#### Schema Migrations

Schema migrations are managed with `sqlx migrate`. If the Garmin data structure changes, new migrations are added to evolve the database schema while preserving existing data.

### 3. Statistics

The application calculates trivial statistics across the parsed activities. The trivial statistics are:

- total number of new activities (not yet in the database)
- total number of activities per type
- total amount of workout time per type
- total distance per type
- total number of activities across all activities

The goal is to give the user a check if the upload is complete and a rough idea of how much effort is in there.

When the tool is executed it shall output these statistics at the end of the run to stdout in json format.

### 4. Error Handling

The application follows a **fail-fast** strategy. On any error (malformed JSON, unreachable database, invalid records), the application prints a descriptive error message to **stderr** and exits immediately with a non-zero exit code.
