---
paths:
  - "web/app/**/*.php"
  - "web/routes/**"
  - "web/config/**"
  - "web/lang/**"
  - "web/tests/**"
---

# Laravel

## Request flow

Controller → Form Request (validation) → Policy (authorization) → one use case → `Inertia::render`
with Resources, or a JSON Resource for `/api/pos/`. A controller method stays under 20 lines and
holds no rules.

## Authorization

- Every route sits behind `auth` (web) or `auth:sanctum` with the `pos` ability (API).
- Policies decide Admin vs DPD. DPD wilayah scope (AUTH-03) is applied in the repository query by an
  explicit scope method, so a forgotten check returns nothing rather than everything; a santri outside
  the scope responds 404.
- Device actions also check that the logged-in pos user is active and Admin.

## Eloquent

- Models live in the feature's `Infrastructure/`, set `$table`, use `HasUuids`, list `$fillable`
  explicitly, and cast dates to `immutable_datetime`.
- Use cases see repository interfaces and domain objects, never models. Repositories map between them.
- Load relations eagerly for lists; read large sets with `lazy()`/`chunkById()`.
- A use case that writes several rows runs inside a transaction port (`Transaksi`) implemented with
  `DB::transaction`.

## Inertia and Resources

- Pass a page only the fields it shows, through a Resource. NIK, phone and address go to a page
  only when it displays them.
- Pages get data as props; they do not call the API. Use named routes; URL parameters are UUIDs.
- Validation and user messages are Indonesian, in `lang/id/`.

## Queues and scheduler

- Jobs carry IDs, never personal data. A job is safe to run twice.
- Import and large reports run as jobs with progress stored in the database; the scheduler runs the
  daily log cleanup (LOG-03).

## API for pos

- Routes under `/api/pos/` in `routes/api.php`. Responses use stable error `kode` values from the
  domain; HTTP status says transport (401, 422), the body says the rule.
- Changing a route, a payload or a rejection `kode` follows the `aksi-perangkat` skill and "Ask first".

## Configuration and logs

- Read `env()` only inside `config/`. Code reads `config()`.
- Activity goes to `log_aktivitas` through the `Log` feature's use case. Laravel's own log gets
  technical context and IDs only.
- PHPStan (Larastan) runs at the level set in Langkah 1 with no baseline growth.
