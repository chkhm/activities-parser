# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

Rust application that parses Garmin Connect activity data from a JSON input file (passed as a CLI argument), stores it in PostgreSQL, and computes statistics. Activities are deduplicated via `INSERT ... ON CONFLICT (activityId) DO NOTHING`. See `Readme.md` for the full specification.

## Build & Run Commands

```bash
cargo build                # Debug build
cargo build --release      # Release build
cargo run                  # Build and run
cargo test                 # Run all tests
cargo test <test_name>     # Run a single test
cargo clippy               # Lint
cargo fmt                  # Format code
cargo check                # Type-check without building
```

## Database

PostgreSQL 16 via Docker Compose, exposed on **port 54320** (not the default 5432):

```bash
cd postgres && docker-compose up -d    # Start database
cd postgres && docker-compose down      # Stop database
```

- Container: `garmin_postgres`
- Password: `my_password`
- Connection: `localhost:54320`

## Project Status

Early stage — `src/main.rs` is a skeleton. The planned architecture involves:
1. Accepting input file path as a CLI argument (`activities.json` as example data)
2. Deserializing JSON array of Garmin activity objects into Rust structs
3. Storing owner data in a separate `owners` table (keyed by `ownerId`)
4. Inserting activities via `INSERT ... ON CONFLICT (activityId) DO NOTHING`
5. Computing aggregate statistics (each statistic in its own function)
6. Schema migrations managed with `sqlx migrate`
7. Fail-fast error handling with descriptive messages to stderr

## Data Shape

`activities.json` contains an array of activity objects. Key fields: `activityId` (unique identifier), `activityName`, `activityType`, `distance`, `duration`, `elevationGain`, `averageSpeed`, `averageHR`, `maxHR`, `calories`, `steps`, `startTimeLocal`, `startLatitude`/`startLongitude`.

## Rust Edition

Uses **edition 2024** (Cargo.toml). Requires nightly Rust toolchain.
