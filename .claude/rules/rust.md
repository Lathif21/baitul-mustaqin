---
paths:
  - "pos/src-tauri/**"
---

# Rust (pos)

## Layout

`pos/src-tauri/src/<fitur>/` with `domain/`, `use_cases/`, `infrastructure/` and `commands.rs`.
`domain/` has no I/O, no Tauri, no SQLite and no clock: time arrives as an argument.

## Errors

- Each layer has a typed error enum; functions return `Result`. Domain rule errors carry the same
  `kode` strings as PHP.
- `unwrap`, `expect` and `panic!` are for tests only. `unsafe` is not used.
- A Tauri command maps errors to `{ kode, pesan }` for the view; the Indonesian `pesan` is built
  there and nowhere deeper.

## Commands and state

- A command parses input, calls one use case, and returns a serializable result. Keep it under
  20 lines.
- Shared state (database pool, sync status, printer) lives in Tauri managed state. Long work runs in
  async commands so the window never freezes.

## Local database

- Migrations in `pos/src-tauri/migrations/`, forward-only, applied at startup.
- One device action = one SQLite transaction that writes the local tables and `antrean_aksi`
  together.
- Enable foreign keys and WAL mode on every connection.

## Sync

- Follow the order, retry and rejection behaviour in `04-tech-setup.md` (Sinkronisasi). After a
  rejection, re-pull the affected santri so local state matches the server.
- The device token is read from the OS credential store, never from a file or the database.

## Hardware

- Printing and other devices sit behind traits (`Printer`), so use cases are tested with fakes and
  ESC/POS stays in `infrastructure/`.

## Lints

- `cargo fmt` and `cargo clippy -- -D warnings` pass. Clippy thresholds in `clippy.toml` match the
  limits in `CLAUDE.md`.
