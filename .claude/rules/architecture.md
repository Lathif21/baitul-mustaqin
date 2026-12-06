---
paths:
  - "web/src/**"
  - "web/resources/js/**"
  - "crates/**"
  - "pos/**"
  - "packages/ui/**"
  - "fixtures/**"
---

# Architecture

Light Clean Architecture. Folder trees and the feature list live in `.claude/docs/04-tech-setup.md`.

## Layers

| Layer | Holds | May depend on |
| --- | --- | --- |
| `Domain` | Entities, value objects, rules, domain errors, repository interfaces (ports) | Nothing outside the language's standard library |
| `UseCases` | One class or function per user action; orchestrates domain and ports | `Domain` |
| `Infrastructure` | PostgreSQL repositories, SQLite, HTTP clients, printers, file storage: adapters implementing ports | `Domain`, `UseCases`, frameworks |
| Entry (`Http`, Inertia pages, Tauri `commands.rs`) | Parse input, call one use case, shape output | `UseCases` |

**Dependency Rule:** dependencies point inward only. Laravel Rust (`laravel::`), Inertia, Tauri and
SQLite appear only in `Infrastructure` and entry code. Use cases receive their adapters as generic
parameters or function arguments. In Rust the layers are modules: `domain.rs`, `use_cases.rs`,
`infrastructure.rs`, `http.rs` (or folders of the same names).

## Between features

- A feature uses another feature only through that feature's use cases or domain types, never
  through its `Infrastructure`.
- Shared value objects that several features need (`NomorSantri`, `KodeWilayah`) live in the feature
  that owns the concept; others import them from there.
- Technical pieces every feature uses and that are not domain concepts (`KodeKesalahan`,
  `GalatPenyimpanan`) live in `web/src/bersama/` (D-52), without Laravel. Nothing domain-specific
  goes there.

## Between apps

- **Server is the authority.** `pos` decides locally so it can work offline; the server re-applies
  every rule when the action arrives.
- **Shared rules** exist once, in the `crates/aturan/` crate used by server and `pos` (D-49), and are
  tested against `fixtures/aturan/`; change them with the `aturan-bersama` skill.
- **Device actions** are the only way `pos` changes server data; change them with the
  `aksi-perangkat` skill.
- **`packages/ui`** is presentation only: props in, events out, no Inertia, no Tauri, no fetching.
