# Development and acceptance

## Environment and services

Follow the [root README](../README.md) and the [environment template](../.env.example).
The [workspace toolchain](../rust-toolchain.toml) pins Rust, rustfmt and Clippy.
Use Node.js 22.21.1, npm and Docker Compose. On Linux x86-64, install lld.
The checked-in [Compose file](../docker-compose.yml) binds the development
services to loopback. Postgres uses port 5434, Redis 6381, Meilisearch 7700 and
Mailpit SMTP 1025 with a mailbox at http://localhost:8025.

The API defaults to port 8080. For a different web origin, set `APP_BASE_URL`
to that exact origin and set the frontend's `VITE_API_URL` to the API URL.
The two tracked card backs are included in the web build. Optional card images
are read under `STORAGE_DIR/cards/<language>/`.

## Dependency versions

The Rust minimum is the workspace's [`rust-version`](../Cargo.toml).
The [pinned toolchain](../rust-toolchain.toml) owns development and acceptance.
Use the checked-in Cargo and npm locks. To verify the minimum version, run
`cargo +1.94.0 check --locked --workspace --all-targets` separately.
Changes to the locks require the full gate and relevant service compatibility checks.

## Setup and startup

An empty local database can start the App. To populate card search from an
official set, use the current [card tools](card-data.md):

```bash
cargo run -p card-sync -- --lang ja --set BT14 --skip-images
cargo run -p api -- reindex
```

Use an existing local database without copying accounts, decks or replays
from any live service.

## Acceptance scope

```bash
./scripts/check.sh
./scripts/check.sh --scope docs
./scripts/check.sh --scope frontend
```

Install frontend dependencies with `npm ci --prefix web` first. The full gate
checks formatting, source and rule references, Clippy, Rust tests and coverage,
plus frontend build and tests. Narrow scopes require a
matching diff. Use `--base REF` to choose the comparison when needed.
Service tests marked ignored require their own owned test database or Redis
instance. See the fixtures in [API tests](../crates/api/src/router_database_tests.rs)
and [recovery tests](../crates/api/src/live_recovery_tests.rs).

### Bot calibration

The [fixed corpus](../crates/match-ai/fixtures/README.md) supports repeatable
debug-profile comparisons. Run serially without other builds:

```bash
cargo test -p match-ai reported_expert_latency -- --ignored --nocapture --test-threads=1
cargo test -p api real_card_expert_api_drive_latency -- --ignored --nocapture --test-threads=1
cargo test -p api paired_real_card_expert_api_games -- --ignored --nocapture --test-threads=1
cargo test -p api paired_starter_expert_api_games -- --ignored --nocapture --test-threads=1
```

Use the [search contract](architecture.md#search-budget-and-reproducibility)
for deadlines and legal fallback. Compare completed games with paired seeds
and both seats. Timing checks omit network/storage, and incomplete games supply
no strength result.

## Project name and stable identifiers

DigiNexus is the product name. Preserve established crate, protocol, storage
and serialized identifiers across branding changes.

## Account deletion and recovery journal

Pending and completed erasure records are private, independent of PostgreSQL
backups and stored as immutable entries under
`STORAGE_DIR/account-erasures` by default. An explicit
`ACCOUNT_ERASURE_JOURNAL_DIR` overrides that path.
See the [replay and persistence contract](architecture.md#matches-persistence-and-presentation).
Keep this journal outside card-image serving and preserve it across restoration.
