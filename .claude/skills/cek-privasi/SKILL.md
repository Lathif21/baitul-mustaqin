---
name: cek-privasi
description: Review a change against UU PDP and requirements PRIV-01 to PRIV-06 before it is reported done. Use at the end of any change that touches santri data, URLs, logs, exports, photos, queues, the pos database or the sync API, or when the user asks for a privacy check.
---

# Cek privasi

Review the diff of the current change (`git diff` against the branch base, plus new files). Answer
every item below with "aman" or a finding with `file:line` and the fix. Rules are in
`.claude/rules/privasi.md`.

1. **URLs and routes**: no nama, NIK, nomor santri, phone or email in a path or query string.
2. **Logs and errors**: `tracing` calls in server and `pos`, `log_aktivitas` entries and exception
   messages carry IDs and codes only.
3. **Job and action payloads**: queued jobs carry IDs; device actions carry only the fields the
   server needs.
4. **Least data out**: every new Resource, Inertia prop, API response and export field is shown or
   used by its consumer.
5. **Access**: every new query or endpoint is scoped (Admin, DPD wilayah, registered device) on the
   server, and a test proves the out-of-scope case is refused.
6. **Photos**: served through the access-checked endpoint; on pos, cached only for santri with izin
   aktif or kedatangan aktif.
7. **Consent and retention**: santri creation still requires consent; new data with personal fields
   has a retention rule (kept, expired, or deleted after use).
8. **Exports**: logged with report name and filter, without names.
9. **Test data**: fixtures and factories are synthetic; no real santri file is added.

Done when all nine items are answered and every finding is fixed or reported to the user.
