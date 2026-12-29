---
paths:
  - "web/src/**"
  - "web/database/**"
  - "web/tests/**"
  - "web/.env.example"
---

# Server (Laravel Rust)

Laravel Rust is beta and pinned (D-50). Before using an API, read its guide in the docs bundled with
the crate (`~/.cargo/registry/src/*/laravel-rust-0.2.0/docs/`, start at `documentation.md`). Never
assume Laravel PHP behaviour.

## Request flow

Route → handler → validated input (`#[laravel::input]` with `#[validate(...)]`) → authorization →
one use case → `inertia::render` with props, or JSON for `/api/pos/`. A handler stays under 20
lines and holds no rules.

## Authorization

- Every web route sits behind the auth middleware; `/api/pos/` routes sit behind the device token
  middleware (D-76).
- Authorization decides Admin vs DPD. Central features go in the Admin-only `rute_pusat` group in
  `web/src/routes/web.rs` (AUTH-04). DPD wilayah scope (AUTH-03) is a `CakupanWilayah` from
  `crate::http::cakupan::cakupan_untuk`, passed to the use case and into every santri repository
  query as a required parameter, so a forgotten check cannot compile; a santri outside the scope
  responds 404 (D-55).
- Device actions also check that the logged-in pos user is active and Admin.

## Data access

- Repositories live in the feature's `infrastructure.rs` and implement the port trait from
  `domain.rs`. Use cases see the trait and domain types, never rows or models.
- Queries use `db::query!` captures or the query builder, never `format!` into SQL. `#[model]` names
  its table explicitly.
- A write that spans several statements runs in `db::transaction`; inside another transaction it
  becomes a savepoint. Catch constraint errors with `db::is_unique_violation` (and friends) and map
  them to domain errors.
- New IDs use `laravel::str::uuid7()`; times are `laravel::time::Timestamp` in UTC.

## Inertia and props

- Pass a page only the fields it shows. NIK, phone and address go to a page only when it displays
  them.
- Pages get data as props; they do not call the API. URL parameters are UUIDs.
- Validation and user messages are Indonesian.

## Queues and scheduler

- Jobs carry IDs, never personal data. A job is safe to run twice.
- Import runs as a job with progress stored in the database (large reports too, once OP-20 is
  decided; reports download directly for now, D-88); the scheduler runs the
  daily log cleanup (LOG-03).

## API for pos

- Routes under `/api/pos/` in `web/src/routes/api.rs`. Responses use stable error `kode` values from
  the domain; HTTP status says transport (401, 422), the body says the rule.
- Changing a route, a payload or a rejection `kode` follows the `aksi-perangkat` skill and "Ask
  first".

## Configuration and logs

- Settings come from `web/.env` through config sections in `web/src/config/`; code reads
  `laravel::config()`, not environment variables.
- Activity goes to `log_aktivitas` through the `log` feature's use case. `tracing` logs get
  technical context and IDs only.
