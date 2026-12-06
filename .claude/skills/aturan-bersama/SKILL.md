---
name: aturan-bersama
description: Add or change a business rule that runs in both the Laravel server and the Rust pos app (jeda, urutan and status kedatangan, scan masuk checks, saran loker, isi QR). Use when such a rule changes, a new one is needed, or PHP and Rust disagree.
---

# Aturan bersama

The rule exists twice; the fixture is what makes it one rule. The fixture always moves first.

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
2. **See red twice.** Run the PHP fixture test and `cargo test`. Done when the new cases fail in
   both, for the expected reason.
3. **PHP.** Implement in the feature's `Domain/` until the PHP side is green.
4. **Rust.** Implement in `pos/src-tauri/src/<fitur>/domain/` with the same function names
   (`camelCase` ↔ `snake_case`) until the Rust side is green.
5. **Verify.** `npm run verify` passes.
6. **Record.** If the rule's meaning changed, update the AC in `02-requirements.md` and record the
   decision with the `catat-keputusan` skill.

## Test wiring

Both suites load every file in `fixtures/aturan/` and dispatch on `aturan` to an adapter. A file whose
`aturan` has no adapter fails both suites, so no case is ever skipped silently.
