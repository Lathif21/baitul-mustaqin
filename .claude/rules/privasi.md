---
paths:
  - "web/**"
  - "pos/**"
  - "packages/ui/**"
---

# Privacy (UU PDP)

Personal data here means: nama, NIK, tanggal and tempat lahir, alamat, no. HP, email, foto, and any
identity number from old data. Requirements PRIV-01 to PRIV-06 apply to every change.

- **Where it never goes:** URLs, query strings, server and `pos` logs, `log_aktivitas`, exception
  messages, job payloads, analytics, commit messages, test fixtures. Use UUIDs to point at a santri.
- **Least data:** a page, Resource, API response or export carries only the fields its user needs.
  The pos snapshot holds the ringkas fields listed in `03-data-model.md`, and photos only for santri
  with izin aktif or kedatangan aktif.
- **Access:** every read is scoped on the server (Admin, DPD wilayah, registered device). Photos are
  served from a private disk through an endpoint that checks access.
- **Consent:** a santri without a consent record cannot be created (PRIV-02).
- **Retention:** activity logs and pos device actions expire after 6 months (D-84; actions still
  waiting for review stay); raw import rows are deleted when a batch finishes; photos leave the pos
  device when no longer needed.
- **Exports:** every export writes a `log_aktivitas` entry with who, which report, and which filter
  (wilayah codes and dates, never names).
- **Test and sample data:** synthetic only. The real Excel file stays out of the repository.
