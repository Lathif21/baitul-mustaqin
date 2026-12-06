# 04 · Tech setup

Perintah, standar kode, dan alur kerja umum ada di `CLAUDE.md` dan `.claude/rules/`. File ini
mencatat stack dan arsitektur khusus proyek ini.

## Stack

Pakai versi stabil terbaru dari setiap komponen saat Langkah 1 dimulai, lalu catat versinya di sini.

| Bagian | Pilihan | Catatan |
| --- | --- | --- |
| Server dan web | Laravel (PHP) | Satu aplikasi untuk Admin, DPD, dan API aplikasi pos |
| Tampilan web | Inertia + Vue 3 (`<script setup>`, Composition API), TypeScript | Dari starter kit Vue resmi Laravel |
| Aplikasi pos | Tauri 2: inti Rust, tampilan Vue 3 + TypeScript | Logika, database lokal, sinkron, dan cetak di Rust |
| Database server | PostgreSQL | Ekstensi `btree_gist` untuk constraint kedatangan |
| Database lokal | SQLite di aplikasi pos | |
| Pekerjaan latar | Antrean Laravel (driver database) dan scheduler | Impor, laporan besar, penghapusan log |
| Autentikasi | Sesi Laravel untuk web; token Sanctum per perangkat untuk API pos | |
| Tes | Pest/PHPUnit (PHP), Vitest (Vue), `cargo test` (Rust), Playwright (web), WebDriver Tauri (pos) | |

### Versi terpasang (Langkah 1, 6 Desember 2026)

| Komponen | Versi |
| --- | --- |
| PHP | 8.5.13 (8.6.0 baru rilis; dipilih 8.5 sampai Larastan dan PHPMD mendukung 8.6) |
| Composer | 2.11.3 |
| Laravel | 13.45.0, dari `laravel/vue-starter-kit` cabang `main` (Fortify 1.44, Wayfinder) |
| Inertia | `inertia-laravel` 3.8.0, `@inertiajs/vue3` 3.11.0 |
| Node / npm | 24.22.3 / 11.19.1 |
| Vue / TypeScript | 3.5.47 / 5.9.3 |
| Tailwind CSS | 4.3.5 |
| Vite+ (build, lint oxlint, format oxfmt; D-44) | 1.8.0 |
| Pest / Vitest | 5.3.7 / 5.1.1 |
| Larastan / Pint / PHPMD | 3.16.0 / 1.32.3 / 3.0.0 |
| PostgreSQL | 18.7 |
| Rust / Tauri | Belum dipasang; menyusul di Langkah 6 |

## Struktur repositori

Satu repositori (monorepo) dengan npm workspaces untuk semua kode Vue.

```
web/                  Laravel + Inertia + Vue
pos/                  Aplikasi pos
  src/                  Tampilan Vue
  src-tauri/            Inti Rust (Cargo crate)
packages/ui/          Komponen Vue bersama web dan pos (UI-04)
fixtures/aturan/      Kasus uji aturan bersama dalam JSON (OFF-05)
fixtures/aksi/        Contoh aksi perangkat sebagai kontrak API pos
tooling/              Workspace alat: batas kode bersama, skrip verify/format, tes Playwright web
  batas-kode.ts         Batas CLAUDE.md untuk oxlint/oxfmt, dipakai semua vite.config.ts
  scripts/              jalankan.mjs (verify, format), cek panjang baris, cek pesan commit
  e2e/web/              Tes end-to-end web (Playwright)
.githooks/            pre-commit, commit-msg, pre-push; aktifkan dengan `npm run hooks:install`
.github/              CI: `npm run verify` dan `npm run test:e2e`
.claude/              Plan dan aturan kerja
package.json          Skrip root: verify, format, test:e2e
```

Konfigurasi Vite+ di root berlaku juga untuk semua workspace, jadi root sengaja tidak punya
`vite.config.ts`; berkas alat di level root tinggal di workspace `tooling/`.

## Arsitektur

Light Clean Architecture sesuai `.claude/rules/architecture.md`: aturan bisnis di `Domain`, alur
di `UseCases`, akses database dan layanan luar di `Infrastructure`, dan lapisan masuk (controller,
halaman, perintah Tauri) tetap tipis. Arah dependensi selalu ke dalam: `Domain` tidak mengenal
Laravel, Eloquent, Tauri, maupun SQLite.

### Server (Laravel)

```
web/app/Features/<Fitur>/
  Domain/             Aturan murni PHP, tanpa Laravel
  UseCases/           Satu class per use case
  Infrastructure/     Model Eloquent, repository, adapter
  Http/               Controller, Form Request, Resource
web/app/Bersama/      Kode teknis lintas fitur (D-45)
  Domain/             Port bersama, misalnya `Transaksi`
  Infrastructure/     `ModelDasar` (UUIDv7, timestamptz), `TransaksiDatabase`, service provider
web/resources/js/pages/<fitur>/      Halaman Inertia
web/resources/js/features/<fitur>/   Komponen Vue khusus web
```

Setiap model Eloquent fitur menurunkan `ModelDasar` dan menyetel `$table`. Repository: interface di
`Domain` fitur, implementasi Eloquent di `Infrastructure`, dan binding di service provider fitur.
Tes arsitektur (`web/tests/Unit/ArsitekturTest.php`) menjaga aturan lapisan dan model ini.

| Fitur | Isi utama | Ada di | Requirement |
| --- | --- | --- | --- |
| `Akun` | Login, sesi, role, wilayah DPD, perangkat | web, pos | AUTH |
| `Wilayah` | Seeder Kemendagri, dropdown berjenjang, DPD | web | WIL |
| `Santri` | Data santri, nomor santri, domisili, calon duplikat, foto | web | SAN, FOTO |
| `Nik` | Validasi NIK lokal; adapter Dukcapil menyusul | web | NIK |
| `Izin` | Penerbitan, pembatalan, kedaluwarsa | web | IZN |
| `Kedatangan` | Aturan scan, jeda, status, koreksi, notifikasi 6 minggu | web, pos | KED |
| `Kamar` | Master kamar, riwayat penghuni | web, pos | KMR |
| `Penitipan` | Loker, jenis barang, penitipan, tanda terima, kejadian | web, pos | TTP |
| `Kartu` | Template dan cetak kartu santri | web | KRT |
| `Impor` | Parser `.xls`, normalisasi, pencocokan wilayah, batch | web | IMP |
| `Laporan` | Pembuat file Excel | web | LAP |
| `Log` | Pencatatan dan penghapusan 6 bulan | web, pos | LOG |
| `Sinkron` | API pos: tarik data, terima aksi perangkat | web, pos | OFF |

### Aplikasi pos (Tauri)

```
pos/src-tauri/src/<fitur>/
  domain/             Aturan murni Rust (aturan bersama)
  use_cases/
  infrastructure/     SQLite, klien HTTP, printer
  commands.rs         Perintah Tauri yang dipanggil tampilan
pos/src/              Halaman dan komponen Vue
```

Tampilan Vue hanya memanggil perintah Tauri dan menampilkan hasilnya; tidak ada aturan bisnis di
TypeScript aplikasi pos. Komponen di `packages/ui` hanya menerima props dan memancarkan event, tanpa
mengimpor Inertia atau API Tauri, agar bisa dipakai di kedua aplikasi.

### Aturan bersama (PHP dan Rust)

Aturan yang dijalankan di server dan aplikasi pos ditulis dua kali: jeda (OP-02), urutan dan status
kedatangan (KED-03), urutan pengecekan scan masuk (KED-01), saran loker (D-30), dan pembeda isi QR
(13 digit = kartu santri, `TT-…` = tanda terima). Agar keduanya tidak menyimpang:

1. Setiap aturan punya kasus uji di `fixtures/aturan/<aturan>.json` (input dan hasil yang
   diharapkan, termasuk batas seperti akhir bulan dan tahun kabisat).
2. Tes PHP dan tes Rust sama-sama membaca semua fixture; `npm run verify` menjalankan keduanya.
3. Mengubah aturan dimulai dari fixture: tambah atau ubah kasus (merah di kedua sisi), lalu ubah
   kedua implementasi sampai hijau.

Server tetap penentu akhir (OFF-02). Aturan yang hanya ada di server tidak diduplikasi: nomor
santri, validasi NIK, izin, impor, laporan.

### Sinkronisasi

- **Local-first**: setiap aksi di aplikasi pos ditulis ke SQLite dan `antrean_aksi` dalam satu
  transaksi, lalu dikirim langsung bila online.
- **Tarik**: snapshot penuh saat perangkat pertama dipasang, lalu perubahan sejak cursor `updated_at`
  per tabel (OFF-03). Data ringkas 44 ribu santri cukup kecil untuk disimpan seluruhnya.
- **Kirim**: aksi dikirim berurutan; server memproses tiap aksi dalam transaksi, menyimpan hasilnya
  di `aksi_perangkat`, dan membalas `diterima` atau `ditolak` dengan alasan. Antrean berhenti di aksi
  yang gagal karena jaringan, tetapi berlanjut melewati aksi yang ditolak aturan.
- **Kontrak**: setiap jenis aksi perangkat punya contoh di `fixtures/aksi/<jenis>.json` yang diuji oleh
  tes Laravel dan tes Rust.
- **API**: `web/routes/api.php` dengan prefix `/api/pos/`, dilindungi token perangkat (AUTH-05).
  Setiap aksi membawa ID pengguna yang login di aplikasi pos; server mengecek pengguna itu aktif dan
  ber-role Admin.

## Perangkat keras

- **Scanner QR**: 2D/imager USB dalam mode keyboard yang mengirim Enter di akhir. Halaman scan
  aplikasi pos menjaga fokus pada input scan.
- **Printer struk thermal**: 58 atau 80 mm (menunggu spesifikasi). Usulan OP-12: Rust mengirim
  perintah ESC/POS langsung lewat USB tanpa dialog; dialog cetak webview sebagai cadangan.
- **Printer kartu PVC**: dari web lewat dialog cetak browser, ukuran CR80 (85,6 × 54 mm) via CSS
  `@page`. Desain final menyusul (KRT-02).
- **Komputer pos**: Windows 10/11 64-bit (OP-14), enkripsi disk aktif (OP-16).

## Dependensi yang dibutuhkan

Setiap penambahan melalui "Ask first" di `CLAUDE.md`; pilih paket yang terawat dan berlisensi
permisif.

- PHP: starter kit Laravel Vue (Inertia), Sanctum, pustaka spreadsheet yang bisa membaca `.xls`
  (BIFF) dan menulis `.xlsx` secara bertahap, pembuat QR code (SVG), linter (Pint, PHPStan/Larastan,
  PHPMD), Pest.
- Rust: Tauri 2 dan plugin yang dibutuhkan (updater, dialog cetak), driver SQLite dengan migrasi,
  klien HTTP, UUIDv7, hash argon2 untuk login offline, pengiriman ESC/POS ke printer USB.
- JavaScript: Vitest, Playwright, pembuat QR untuk pratinjau bila perlu, crop foto (atau canvas).

## Lingkungan

| Lingkungan | Fungsi | Data |
| --- | --- | --- |
| Lokal | Pengembangan | Data sintetis dari seeder; tidak pernah data santri asli |
| Staging | Uji coba pengurus, latihan impor, uji aplikasi pos | Salinan data lama yang disamarkan atau hasil impor uji; build pos staging mengarah ke server staging |
| Produksi | Pemakaian nyata | Hosting OP-07, backup database dan foto harian, disimpan minimal 30 hari |

Database PostgreSQL lokal: role `baitul_mustaqin` (password hanya di `web/.env`), dengan database
`baitul_mustaqin` (pengembangan), `baitul_mustaqin_test` (tes Pest, lewat `phpunit.xml`), dan
`baitul_mustaqin_e2e` (Playwright, dimigrasi ulang tiap jalan). Koneksi selalu memakai zona waktu
UTC (`config/database.php`), apa pun zona waktu server PostgreSQL. CI memakai kontainer
`postgres:18` tanpa password.

Konfigurasi web lewat `.env` Laravel. Alamat server untuk aplikasi pos ditetapkan saat build per
lingkungan; token perangkat disimpan di penyimpanan kredensial sistem operasi, bukan di file biasa.

## Pekerjaan terjadwal dan latar

- Scheduler Laravel, harian: hapus log aktivitas berumur lebih dari 6 bulan (LOG-03).
- Worker antrean (`queue:work`, dijaga process manager di produksi): impor dan laporan besar.
- Kedaluwarsa izin tidak butuh job karena dihitung dari `kedaluwarsa_at`.

## Integrasi

- **Wilayah Kemendagri**: dataset diimpor lewat `WilayahSeeder` (D-11, D-47), bukan API saat runtime.
  Sumber, lisensi, dan cara memperbarui ada di `web/database/data/README.md`.
- **Dukcapil**: belum ada. Fitur `Nik` menyediakan antarmuka verifikasi agar adapter Dukcapil bisa
  ditambahkan setelah PKS (D-22) tanpa mengubah alur pendaftaran dan izin.
