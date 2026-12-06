---
paths:
  - "web/app/**/*.php"
  - "web/resources/js/**"
  - "pos/src/**"
  - "pos/src-tauri/src/**"
  - "packages/ui/**"
---

# Clean code

## Names

- Domain concepts use the terms in `.claude/docs/01-overview.md`, in Indonesian (`Santri`,
  `kedatanganAktif`, `jeda_terpenuhi`). Technical concepts stay English (`Repository`, `UseCase`,
  `Controller`). One concept, one name, in every language and layer.
- A name says what the thing is or does; a reader never needs the body to understand the call.
  Abbreviate only `NIK`, `DPD`, `QR`, `RT`, `RW`.
- Booleans read as a yes/no statement: `sedangDiPondok`, `izinAktif`, `is_jeda_terpenuhi`.

## Functions

- One function, one job, at one level of abstraction. Up to 20 lines and 3 parameters; when more
  values belong together, pass a value object (`RentangWaktu`, `DataPendaftaran`).
- A function either answers a question or changes state, never both.
- Choose behaviour with separate functions, not boolean flag parameters.

## Values and time

- Domain values are immutable value objects that validate themselves on creation: `NomorSantri`,
  `Nik`, `KodeWilayah`, `KodeLoker`. An invalid one cannot exist.
- Domain code receives the current time as an argument; it never reads the clock. This keeps rules
  testable and lets `pos` apply a rule at the moment an action happened offline.
- Times carry their zone. Store UTC; show WIB.

## Errors

- A broken business rule is a typed domain error (a PHP exception class or a Rust enum variant) with
  a stable `kode` such as `jeda_belum_terpenuhi`. The `kode` is identical in PHP, Rust and the Vue
  message keys.
- Failure is never signalled by `null`, `false`, `-1` or an empty string.
- Catch an error only where you can handle it; translate it to an Indonesian user message at the
  edge (controller, Tauri command), and nowhere else.

## Comments and formatting

- Comments explain why; the code says what. Delete commented-out code.
- The formatter owns layout. Keep files near 200 lines; split by responsibility when they grow.
