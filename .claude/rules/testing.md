---
paths:
  - "web/tests/**"
  - "web/src/**"
  - "crates/**"
  - "pos/**"
  - "packages/ui/**"
  - "fixtures/**"
  - "e2e/**"
---

# Testing

## Loop

Red, green, refactor, one behaviour at a time: write one failing test, watch it fail for the
expected reason, write the least code that passes, then clean up with the tests green.

## Naming

- Name tests as the behaviour in Indonesian domain language, with the requirement ID on the group:
  `describe('KED-01 scan masuk')` → `it('menolak santri tanpa izin aktif')`. Rust:
  `mod ked_01_scan_masuk { #[test] fn menolak_santri_tanpa_izin_aktif() }`.
- Every acceptance criterion in the task maps to at least one named test, or to a manual check you
  state in your report.

## Levels

| Level | Tool | Covers |
| --- | --- | --- |
| Domain | `cargo test` (`#[cfg(test)] mod tests` beside the code) | Rules and value objects; no database, no framework, fixed time |
| Shared rules | `cargo test` in `crates/aturan/` reading `fixtures/aturan/` | One implementation for server and `pos` |
| Use case | `cargo test` with `#[tokio::test]` | Orchestration with in-memory fakes of the ports (`memori.rs`) |
| Feature | `#[laravel::test]` in `web/tests/` on real PostgreSQL | Routes, authorization, DPD scope, constraints, device action API |
| Local storage | `cargo test` on in-memory SQLite | `pos` writes, queue order, sync handling |
| Component | Vitest | Vue components with props and events |
| End-to-end | Playwright (`web`), Tauri WebDriver (`pos`) | Key user flows, including offline then sync |

## Good tests

- Arrange with factories that produce synthetic data (Faker `id_ID`, valid generated NIK). Real
  santri data never enters the repository or a test.
- Fake only ports you own; never mock Laravel Rust or Tauri internals.
- Integration tests take `_app: Application` (or `app`) and return `laravel::Result<()>`, so they
  use `?` instead of `unwrap`. Each test gets its own database copy, rolled back at the end.
- Pass a fixed time; a test that depends on today's date is a bug.
- One reason to fail per test. No sleeps, no order dependence, no network. A flaky test is fixed or
  reported, never retried into green.
