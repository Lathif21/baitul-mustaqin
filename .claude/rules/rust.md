---
paths:
  - "web/src/**"
  - "web/tests/**"
  - "web/database/**"
  - "crates/**"
  - "pos/src-tauri/**"
  - "Cargo.toml"
---

# Rust (server, pos, shared crates)

## Layout

- Server: `web/src/features/<fitur>/` (see `server.md`).
- Pos: `pos/src-tauri/src/<fitur>/` with `domain/`, `use_cases/`, `infrastructure/` and
  `commands.rs`.
- Shared rules: `crates/aturan/`, a pure library used by both.
- `domain` has no I/O, no framework (Laravel Rust, Tauri), no SQLite and no clock: time arrives as
  an argument.

## Errors

- Each layer has a typed error enum (`thiserror`); functions return `Result`. Domain rule errors
  implement `KodeKesalahan` with the same `kode` strings in server, pos and the Vue message keys.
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

## Crates and size (D-50)

- Versions live in `[workspace.dependencies]` of the root `Cargo.toml`; members use
  `name.workspace = true`. Enable only the features you need; adding a crate or feature is "Ask
  first".
- Release builds use the size profile in the root `Cargo.toml`. Build output lives outside the
  repository (`.cargo/config.toml`).

## Lints

- `cargo fmt` and `cargo clippy --all-targets -- -D warnings` pass. Lints are set once in
  `[workspace.lints]`; thresholds in `clippy.toml` match the limits in `CLAUDE.md`.
- Ports are traits with `fn ...(&self) -> impl Future<Output = ...> + Send`; implementations may use
  `async fn`. Use cases take adapters as generic parameters.
