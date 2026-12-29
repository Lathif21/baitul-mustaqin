# Fixture impor data lama

Lembar kerja karangan untuk tes impor (IMP-01 s.d. IMP-06). Semua nama dan nomor di sini dikarang; file Excel
data santri yang asli tidak pernah masuk repo (PRIV).

`data-lama-sintetis.xlsx` dibuat oleh `node tooling/scripts/buat-fixture-impor.mjs`; ubah isinya di
skrip itu, lalu jalankan ulang. Seperti file asli (IMP-01), lembar ini tanpa baris judul; tata
letaknya mengikuti asumsi D-64:

| Baris | Isi | Hasil yang diharapkan |
| --- | --- | --- |
| 1 | Kolom urut, tanggal lahir dan tanggal masuk berupa sel tanggal | Terbaca |
| 2 | Kolom ekor bergeser: jenis dan nomor identitas sebelum jumlah dan tanggal masuk | Terbaca |
| 3 | Kosong | Dilewati |
| 4 | Nama kosong | Gagal, `baris_tanpa_nama` |
| 5 | Dua tanggal masuk | Gagal, `isian_ganda_tanggal_masuk` |
| 6 | `Perempuan`, tanggal lahir hanya tahun | Terbaca, `P`, tanggal lahir perlu dilengkapi |
| 7 | Jenis kelamin kosong, NIK putri (tanggal + 40) | Terbaca, `P` dari NIK (IMP-02) |
| 8 | Jenis kelamin `X`, tanpa NIK | Gagal, `jenis_kelamin_tidak_dikenal` |
| 9 | Kab/kota salah ketik `KAB MALNG` | Terbaca, kab/kota masuk antrean manual (IMP-03) |
| 10 | NIK dengan tahun lahir lain, jumlah kedatangan 99 sejak 2025 | Terbaca; saat disimpan perlu cek: NIK perlu dilengkapi, kedatangan di atas batas (IMP-05, IMP-06) |
| 11 | Kab/kota kosong | Terbaca; saat disimpan gagal, `kabkota_kosong` (D-70) |

Dipakai oleh tes adaptor `lembar.rs`, tes fitur `web/tests/database/impor.rs`, dan
`tooling/e2e/web/impor.spec.ts`. Belum ada fixture `.xls`: pembacaannya ditangani calamine yang
sama, dan dicek manual dengan file `.xls` contoh sebelum impor pertama.
