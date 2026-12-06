---
name: aturan-bersama
description: Add or change a business rule that runs in both the Laravel Rust server and the Tauri pos app (jeda, urutan and status kedatangan, scan masuk checks, saran loker, isi QR). Use when such a rule changes, a new one is needed, or server and pos behave differently.
---

# Aturan bersama

The rule exists once, in the `crates/aturan/` crate that the server (`web`) and `pos` both depend on
(D-49). The fixture is its specification and always moves first.

## Fixture format

`fixtures/aturan/<aturan>.json`:

```json
{
  "aturan": "jeda",
  "kasus": [
    {
      "nama": "keluar 31 Januari boleh masuk 28 Februari",
      "input": { "waktu_keluar_terakhir": "2027-01-31T10:00:00+07:00", "waktu_scan": "2027-02-28T08:00:00+07:00" },
      "hasil": { "boleh": true }
    }
  ]
}
```

- Inputs are plain JSON: ISO 8601 times with offset, codes as strings, no database IDs.
- A rejection's `hasil` holds the domain error `kode` (`masih_di_pondok`, `tanpa_izin`,
  `jeda_belum_terpenuhi`, `nik_belum_valid`, …). The same `kode` is the Vue message key.
- Cover the edges: month ends, leap years, exact minute boundaries, kedatangan ke-10 and ke-11,
  "belum diisi" counted as 0, all loker taken, ties (loker with the lowest kode wins).

## Steps

1. **Write the cases.** Add or change cases in the fixture. Done when every behaviour the change
   introduces has a case, and every edge above that applies has one.
2. **See red.** Run `cargo test -p aturan`. Done when the new cases fail for the expected reason.
3. **Implement** in `crates/aturan/src/<aturan>.rs`: pure Rust, no Laravel, Tauri, SQLite or clock
   (time arrives as an argument). Done when the fixture test is green.
4. **Wire.** The server and `pos` call the crate from their use cases; neither copies the rule.
5. **Verify.** `npm run verify` passes.
6. **Record.** If the rule's meaning changed, update the AC in `02-requirements.md` and record the
   decision with the `catat-keputusan` skill.

## Test wiring

The crate's test loads every file in `fixtures/aturan/` and dispatches on `aturan` to an adapter. A
file whose `aturan` has no adapter fails the test, so no case is ever skipped silently.
