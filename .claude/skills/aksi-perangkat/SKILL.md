---
name: aksi-perangkat
description: Add or change a device action that the pos app records offline and syncs to the server (scan masuk, penitipan, scan keluar, pengambilan, kejadian penitipan, jenis barang baru). Use when an action's payload, handling or rejection codes change, or a new action is needed.
---

# Aksi perangkat

A device action changes the `/api/pos/` contract, so confirm the change in chat first ("Ask first").
The sync design is in `.claude/docs/04-tech-setup.md` (Sinkronisasi); the tables are `aksi_perangkat`
on the server and `antrean_aksi`, `perlu_ditinjau` in SQLite.

## Steps

1. **Contract.** Write `fixtures/aksi/<jenis>.json`: one example of an accepted action and one per
   rejection `kode`. Every action has `id` (UUIDv7 from the device), `jenis`, `terjadi_at` (ISO 8601
   with offset), `pengguna_id`, and `isi`. Entities the action creates carry device-made UUIDs inside
   `isi`. Done when the user approves the shape.
2. **Server.** In the `Sinkron` feature: validate `isi`, call the owning feature's use case (which
   applies shared rules at `terjadi_at`), write the rows and the `aksi_perangkat` row in one
   transaction, and write `log_aktivitas` with `sumber = pos`. A repeated `id` returns the stored
   result without processing.
   Done when `#[laravel::test]` feature tests post every example in the fixture and get the expected result,
   and posting the accepted example twice creates no new rows.
3. **Pos.** Write the local use case: one SQLite transaction updates local tables and appends to
   `antrean_aksi`. The sender keeps order; a network error stops the queue, a rejection moves the
   action to `perlu_ditinjau` and re-pulls the affected santri.
   Done when Rust tests show: the action serializes exactly to the fixture example, works offline,
   survives a restart while queued, and lands in `perlu_ditinjau` on rejection.
4. **Flow.** Extend the pos end-to-end test: do the action offline, reconnect, see it synced or listed
   for review.
5. **Plan.** Update `03-data-model.md` (after approval for any schema change) and the AC in
   `02-requirements.md`; record decisions with the `catat-keputusan` skill.
