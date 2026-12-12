# Fixture aksi perangkat

Kontrak API `/api/pos/` antara aplikasi pos dan server. Satu file per jenis aksi,
`<jenis>.json`, berisi satu contoh aksi yang diterima dan satu contoh per `kode` penolakan.

Setiap aksi punya:

| Field | Isi |
| --- | --- |
| `id` | UUIDv7 buatan perangkat; server memakainya untuk idempotensi |
| `jenis` | Jenis aksi, misalnya `scan_masuk` |
| `terjadi_at` | Waktu kejadian, ISO 8601 dengan offset |
| `pengguna_id` | Pengguna yang login di aplikasi pos |
| `isi` | Data aksi; entitas baru membawa UUID buatan perangkat |

File berisi `jenis`, `keterangan`, dan `contoh`. Setiap contoh punya `nama`, `pengguna` (`admin`,
`dpd`, atau `tidak_dikenal`: tes mengganti `pengguna_id` dengan akun itu), `sebelumnya` (data yang
disiapkan tes lebih dulu), `aksi`, dan `hasil` yang diharapkan di balasan (`status`, lalu `hasil` atau
`kode`). `umum.json` berisi penolakan yang berlaku untuk semua jenis aksi.

Tes Laravel dan tes Rust sama-sama memakai contoh di folder ini. Hanya data sintetis.

Mengubah bentuk aksi berarti mengubah API pos: tanyakan dulu, lalu ikuti skill `aksi-perangkat`.
