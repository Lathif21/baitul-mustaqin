---
paths:
  - "web/database/**"
  - "web/app/**/Infrastructure/**"
  - "pos/src-tauri/migrations/**"
  - "pos/src-tauri/src/**/infrastructure/**"
---

# Database

`.claude/docs/03-data-model.md` is the schema's source of truth. A migration and its matching edit
to `03-data-model.md` land in the same change, after approval ("Ask first").

## Migrations

- One logical change per migration, named for it (`create_kedatangan_table`,
  `add_perangkat_id_to_kedatangan`).
- Never edit a migration that has run outside your machine; add a new one.
- Production changes are forward-only: add, backfill, then switch, so a running `pos` app on the old
  shape keeps working until it updates.
- Partial unique indexes, exclusion constraints and other features the Schema Builder lacks go in
  `DB::statement` inside the migration.

## Integrity in the database

The database enforces what must never break, even if code has a bug: foreign keys, unique keys,
`CHECK` constraints, one domisili terkini, one izin aktif, one kedatangan aktif, no overlapping
kedatangan. Application checks give friendly messages; constraints give the guarantee.

## Queries

- Parameters always (Eloquent, query builder bindings, prepared statements in Rust).
- Every column used to filter, join or sort in a list, report or sync cursor has an index.
- Large reads stream (`lazy`, `chunkById`, cursors); reports never load all santri into memory.

## Seeders and data

- Seeders load wilayah from a data file and create synthetic santri only.
- Real santri files are never committed and never used outside staging and production.

## SQLite (pos)

- Same table and column names as the server for synced data, so sync maps fields one to one.
- Local-only tables (`antrean_aksi`, `perlu_ditinjau`, `sesi_lokal`, `status_sinkron`) are never sent
  to the server as rows.
