# 04 · Tech setup

Perintah, standar kode, dan alur kerja umum ada di `CLAUDE.md` dan `.claude/rules/`. File ini
mencatat stack dan arsitektur khusus proyek ini.

## Stack

Pakai versi stabil terbaru dari setiap komponen saat Langkah 1 dimulai, lalu catat versinya di sini.

| Bagian | Pilihan | Catatan |
| --- | --- | --- |
| Server dan web | Laravel Rust (D-49) | Satu binary untuk Admin, DPD, API aplikasi pos, antrean, dan scheduler |
| Tampilan web | Inertia + Vue 3 (`<script setup>`, Composition API), TypeScript | Kerangka `laravel/rust` dengan React diganti Vue |
| Aplikasi pos | Tauri 2: inti Rust, tampilan Vue 3 + TypeScript | Logika, database lokal, sinkron, dan cetak di Rust |
| Database server | PostgreSQL | Ekstensi `btree_gist` untuk constraint kedatangan |
| Database lokal | SQLite di aplikasi pos | |
| Pekerjaan latar | Antrean Laravel Rust (driver database) dan scheduler | Impor, laporan besar (OP-20), penghapusan log |
| Autentikasi | Sesi Laravel Rust untuk web; token perangkat buatan sendiri (hash di database) untuk API pos | Laravel Rust belum punya pengganti Sanctum |
| Tes | `cargo test` (Rust, termasuk `#[laravel::test]` dengan PostgreSQL), Vitest (Vue), Playwright (web), WebDriver Tauri (pos) | |

### Versi terpasang (Langkah 1, 6 Desember 2026)

| Komponen | Versi |
| --- | --- |
| Rust | 1.100.1 (edisi 2024); minimal 1.99 untuk Laravel Rust |
| Laravel Rust | `laravel-rust` 0.2.0 (beta, dikunci `=0.2.0`, D-50), fitur `inertia`, `minijinja`, `database-postgres` |
| Inertia | `@inertiajs/vue3` 3.11.0 |
| Node / npm | 24.22.3 / 11.19.1 |
| Vue / TypeScript | 3.5.47 / 5.9.3 |
| Tailwind CSS | 4.3.5 |
| Huruf / ikon (D-66) | `@fontsource-variable/plus-jakarta-sans` 5.3.1 / `lucide-vue-next` 1.0.0 |
| Vite+ (build, lint oxlint, format oxfmt; D-44) | 1.8.0 |
| Vitest / Playwright | 5.1.1 / 1.65.2 |
| PostgreSQL | 18.7 |
| Tauri | 2.13 (rusqlite 0.43 bundled, D-90) |

Toolchain Rust di Windows: `stable-x86_64-pc-windows-msvc` butuh Visual Studio Build Tools (C++),
yang memerlukan persetujuan administrator. Sampai terpasang, PC pengembangan memakai
`stable-x86_64-pc-windows-gnullvm` dengan LLVM-MinGW (winget, tanpa admin). Di gnullvm, `tauri dev`
(debug) butuh `WebView2Loader.dll` disalin dari `~/.cargo/build/baitul-mustaqin/debug/` ke
`target/debug/` (hanya untuk dev; MSVC menautkannya statis). CI memakai Linux dengan WebKitGTK
(`libwebkit2gtk-4.1-dev`, `librsvg2-dev`) agar crate pos ikut ter-build.

## Struktur repositori

Satu repositori (monorepo): workspace Cargo untuk semua kode Rust dan npm workspaces untuk semua
kode Vue.

```
web/                  Laravel Rust + Inertia + Vue (crate `web`, library `app`)
  src/                  Kode Rust server
  database/             Migrasi Rust, seeder, data wilayah
  resources/            Halaman dan komponen Vue, template HTML
  tests/                Tes integrasi dengan PostgreSQL
pos/                  Aplikasi pos
  src/                  Tampilan Vue
  src-tauri/            Inti Rust (anggota workspace Cargo)
crates/aturan/        Crate aturan bersama server dan pos (dibuat di Langkah 5)
packages/ui/          Komponen Vue, format tanggal/waktu, dan tema bersama (UI-04, D-57, D-66)
fixtures/aturan/      Kasus uji aturan bersama dalam JSON (OFF-05)
fixtures/aksi/        Contoh aksi perangkat sebagai kontrak API pos
tooling/              Workspace alat: batas kode bersama, skrip verify/format, tes Playwright web
  batas-kode.ts         Batas CLAUDE.md untuk oxlint/oxfmt, dipakai semua vite.config.ts
  scripts/              jalankan.mjs (verify, format), cek panjang baris, cek pesan commit
  e2e/web/              Tes end-to-end web (Playwright)
.githooks/            pre-commit, commit-msg, pre-push; aktifkan dengan `npm run hooks:install`
.github/              CI: `npm run verify` dan `npm run test:e2e`
Cargo.toml            Workspace Cargo: versi dependensi, lint Clippy, profil rilis (D-50)
clippy.toml           Ambang batas kode CLAUDE.md untuk Clippy
.cargo/config.toml    Folder build Cargo di luar repositori (`~/.cargo/build/baitul-mustaqin`)
.claude/              Plan dan aturan kerja
package.json          Skrip root: verify, format, test:e2e
```

Konfigurasi Vite+ di root berlaku juga untuk semua workspace, jadi root sengaja tidak punya
`vite.config.ts`; berkas alat di level root tinggal di workspace `tooling/`.

## Arsitektur

Light Clean Architecture sesuai `.claude/rules/architecture.md`: aturan bisnis di `Domain`, alur
di `UseCases`, akses database dan layanan luar di `Infrastructure`, dan lapisan masuk (controller,
halaman, perintah Tauri) tetap tipis. Arah dependensi selalu ke dalam: `domain` tidak mengenal
Laravel Rust, Tauri, maupun SQLite.

### Server (Laravel Rust)

```
web/src/features/<fitur>/
  domain.rs           Aturan murni Rust, tanpa Laravel; port (trait repository)
  use_cases.rs        Satu struct per use case, generik atas port
  infrastructure.rs   Repository PostgreSQL (`db::query!`), adapter
  memori.rs           Repository di memori untuk tes unit (`#[cfg(test)]`)
  http.rs             Handler, input tervalidasi, props Inertia (bila ada)
web/src/bersama/      Kode teknis lintas fitur tanpa Laravel (D-45): `KodeKesalahan`, `GalatPenyimpanan`
web/src/http/         Middleware dan handler umum (beranda)
web/src/routes/       Rute web dan API
web/database/migrations/  Migrasi Rust; tabel domain ditulis dalam SQL (timestamptz, CHECK)
web/database/seeders/     Seeder (`db:seed`), termasuk wilayah
web/resources/js/pages/<fitur>/      Halaman Inertia
web/resources/js/features/<fitur>/   Komponen Vue khusus web
```

Sebuah file boleh dipecah menjadi folder (`domain/mod.rs`, …) bila melewati sekitar 200 baris.
Repository: trait di `domain` fitur, implementasi PostgreSQL di `infrastructure`; use case menerima
implementasinya sebagai parameter generik. Kunci UUIDv7 dibuat dengan `laravel::str::uuid7()`;
kolom waktu `timestamptz` diisi UTC. Transaksi memakai `db::transaction` di `infrastructure`; di
dalam transaksi lain ia menjadi savepoint.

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
| `Pembaruan` | Rilis pos di server, cek dan pasang pembaruan di pos | web, pos | OP-15 |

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

### Aturan bersama (server dan pos)

Aturan yang dijalankan di server dan aplikasi pos ditulis sekali di crate `crates/aturan/` dan
dipakai keduanya (D-49): jeda (OP-02), urutan dan status
kedatangan (KED-03), urutan pengecekan scan masuk (KED-01), saran loker (D-30), dan pembeda isi QR
(13 digit = kartu santri, `TT-…` = tanda terima). Crate ini murni Rust: tanpa Laravel, Tauri,
SQLite, maupun jam sistem; waktunya memakai `jiff` dengan offset WIB tetap (D-75).

1. Setiap aturan punya kasus uji di `fixtures/aturan/<aturan>.json` (input dan hasil yang
   diharapkan, termasuk batas seperti akhir bulan dan tahun kabisat).
2. Tes crate `aturan` membaca semua fixture; `npm run verify` menjalankannya.
3. Mengubah aturan dimulai dari fixture: tambah atau ubah kasus (merah), lalu ubah crate sampai
   hijau. Server dan pos ikut berubah karena memakai crate yang sama.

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
  tes server dan tes aplikasi pos.
- **API** (D-78): `web/src/routes/api.rs` dengan prefix `/api/pos/`, dilindungi middleware token
  perangkat (AUTH-05, D-76). `GET /tarik/{tabel}?cursor=` (cursor `<mikrodetik>_<uuid>`, 1000 baris,
  baris yang berubah kurang dari 5 detik lalu ditahan), `GET /santri/{id}`, `GET /santri/{id}/foto`,
  `POST /aksi` (`{ "aksi": [...] }`, paling banyak 50; balasan `{ "hasil": [{ id, status, kode?,
  hasil? }] }`; kiriman yang tidak bisa dibaca dibalas 422 `kiriman_tidak_sah`), `GET /perangkat`
  (D-76), dan `POST /masuk` (login Admin di pos, balasan `{ pengguna_id, nama_tampilan }` atau 422
  `kredensial_salah`/`akun_terkunci`, D-93), `GET /pembaruan/{target}/{arch}/{versi}` (manifest
  updater Tauri `{ version, notes, url, signature }`, atau 204 bila tidak ada versi lebih baru) dan
  `GET /pembaruan/unduh/{versi}` (installer dari disk privat `pos-rilis/<versi>/`; versi yang bukan
  `MAYOR.MINOR.PATCH` dibalas 404, D-98).
  Setiap aksi membawa ID pengguna yang login di aplikasi pos; server mengecek pengguna itu aktif dan
  ber-role Admin.
  Jenis aksi: `jenis_barang_baru` (D-78), `scan_masuk` dan `scan_keluar` (D-79).

## Perangkat keras

- **Scanner QR**: 2D/imager USB dalam mode keyboard yang mengirim Enter di akhir. Halaman scan
  aplikasi pos menjaga fokus pada input scan.
- **Printer struk thermal**: 58 atau 80 mm (menunggu spesifikasi). Rust mengirim perintah ESC/POS
  tanpa dialog ke printer yang dibagikan di Windows dengan nama `STRUK` (D-96).
- **Printer kartu PVC**: dari web lewat dialog cetak browser, ukuran CR80 (85,6 × 54 mm) via CSS
  `@page`. Desain final menyusul (KRT-02).
- **Komputer pos**: Windows 10/11 64-bit (D-98), BitLocker aktif (D-99).

## Dependensi yang dibutuhkan

Setiap penambahan melalui "Ask first" di `CLAUDE.md`; pilih paket yang terawat dan berlisensi
permisif. Crate dipakai dengan fitur seminimal mungkin (`default-features = false` bila bisa) dan
didaftarkan di `[workspace.dependencies]` root (D-50).

- Server (Rust): `laravel-rust`, `serde`, `serde_json`, `thiserror`, `tokio`, `tracing`, `calamine`
  (pembaca `.xls`/`.xlsx`, D-64), `jiff` (waktu di crate `aturan`, D-75), `sha2` (hash token
  perangkat, D-76), `rust_xlsxwriter` (penulis `.xlsx` laporan, D-88), `qrcode` (QR code SVG untuk
  kartu) (terpasang).
- Pos (Rust): `tauri`, `tauri-build`, `rusqlite` (bundled) (terpasang, D-90); `jiff`, `serde_json`,
  `uuid` (v7), `ureq` (`native-tls`, `json`), `argon2`, `keyring` (`windows-native`) (terpasang,
  D-93, D-94); `tauri-plugin-updater` (`native-tls`, tanpa fitur bawaan) untuk pembaruan dari
  server sendiri (D-98, terpasang). ESC/POS
  ke printer struk tanpa dependensi tambahan (printer berbagi Windows, D-96).
- JavaScript: Vitest, Playwright, WebdriverIO 10 dan `edgedriver` untuk tes e2e pos (terpasang,
  D-97; `tauri-driver` dipasang per komputer), pembuat QR untuk pratinjau bila perlu, crop foto
  (atau canvas).

## Lingkungan

| Lingkungan | Fungsi | Data |
| --- | --- | --- |
| Lokal | Pengembangan | Data sintetis dari seeder; tidak pernah data santri asli |
| Staging | Uji coba pengurus, latihan impor, uji aplikasi pos | Salinan data lama yang disamarkan atau hasil impor uji; build pos staging mengarah ke server staging |
| Produksi | Pemakaian nyata | Hosting OP-07, backup database dan foto harian, disimpan minimal 30 hari |

Database PostgreSQL lokal: role `baitul_mustaqin` (password hanya di `web/.env`, izin `CREATEDB`),
dengan database `baitul_mustaqin` (pengembangan) dan `baitul_mustaqin_e2e` (Playwright, dimigrasi
ulang tiap jalan). `cargo test` meminjam salinan bernomor dari database `DATABASE_URL`
(`baitul_mustaqin_1`, …), dimigrasi sekali dan di-rollback per tes. Laravel Rust menyimpan waktu
dalam UTC. CI memakai kontainer `postgres:18` tanpa password.

Rilis server: `cargo build --release -p web` dan `npm run build -w web`. Di server cukup binary
`target/release/web` beserta folder `web/public/`, `web/resources/views/`, dan `web/storage/`,
dijalankan dari folder itu (atau `APP_BASE_PATH`): `web migrate --force`, lalu `web serve`,
`web queue:work`, dan cron `web schedule:run` tiap menit. Health check di `/up`.

Konfigurasi web lewat `web/.env` (`DATABASE_URL`, `APP_KEY`, …); lama sesi 12 jam (D-51) ditetapkan di `web/src/app.rs`. Alamat server untuk aplikasi pos ditetapkan saat build per
lingkungan; token perangkat disimpan di penyimpanan kredensial sistem operasi, bukan di file biasa.

## Pekerjaan terjadwal dan latar

- Scheduler Laravel Rust (`schedule:run` lewat cron, atau `schedule:work`), harian pukul 02.00 WIB
  (`daily_at("19:00")`, karena scheduler memakai UTC) dengan `on_one_runner`: hapus log aktivitas
  berumur lebih dari 6 bulan (LOG-03, D-56), dan hapus aksi perangkat yang melewati masa simpan
  6 bulan (D-84).
- Worker antrean (`queue:work`, dijaga process manager di produksi): impor; laporan besar menyusul
  bila OP-20 diputuskan (laporan kini diunduh langsung, D-88).
- Kedaluwarsa izin tidak butuh job karena dihitung dari `kedaluwarsa_at`.

## Integrasi

- **Wilayah Kemendagri**: dataset ikut di dalam binary dan dimuat lewat seeder `wilayah` (D-11, D-47),
  bukan API saat runtime.
  Sumber, lisensi, dan cara memperbarui ada di `web/database/data/README.md`.
- **Dukcapil**: belum ada. Fitur `Nik` menyediakan antarmuka verifikasi agar adapter Dukcapil bisa
  ditambahkan setelah PKS (D-22) tanpa mengubah alur pendaftaran dan izin.
