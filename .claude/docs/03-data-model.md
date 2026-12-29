# 03 · Data model

Dua database: **PostgreSQL** di server (sumber kebenaran) dan **SQLite** di aplikasi pos (salinan
lokal dan antrean). Aturan migrasi ada di `.claude/rules/database.md`.

## Konvensi server (Laravel Rust)

- Nama tabel dan kolom memakai istilah domain dalam `snake_case`, **tunggal** (`santri`, bukan
  `santris`). Model `#[model]` Laravel Rust menyebut tabelnya secara eksplisit
  (`#[model(table = "santri")]`) karena pluralisasi bawaannya berbahasa Inggris.
- Primary key `id` bertipe UUID (UUIDv7, `laravel::str::uuid7()` atau kunci `Uuid` pada `#[model]`). Entitas yang bisa dibuat di aplikasi pos
  (kedatangan, penitipan, barang titipan, kejadian penitipan, jenis barang) memakai UUID yang dibuat
  perangkat, sehingga ID yang sama dipakai di kedua database.
- `created_at`/`updated_at` bertipe `timestamptz`. Waktu disimpan dalam UTC dan ditampilkan dalam
  WIB; waktu kedatangan dan penitipan dibulatkan ke menit. `updated_at` juga menjadi cursor
  sinkronisasi, jadi setiap tabel yang ditarik aplikasi pos punya indeks pada `updated_at`.
- Tabel domain ditulis sebagai SQL di dalam migrasi Rust, karena Schema Builder Laravel Rust membuat
  `timestamp` tanpa zona waktu dan tidak punya CHECK komposit, indeks unik parsial, maupun exclusion
  constraint.
- Tabel bawaan Laravel Rust dipakai sesuai fungsinya: `sessions` (`user_id` UUID), `cache`,
  `cache_locks`, `jobs`, `job_batches`, `job_batch_jobs`, `failed_jobs`.

## Wilayah dan akun

**wilayah** — seed Kemendagri; PK teks, bukan UUID.
| Kolom | Tipe | Aturan |
| --- | --- | --- |
| kode | text PK | Tanpa titik: `35`, `3517`, `351701`, `3517012001` |
| nama | text | |
| tingkat | enum `provinsi`, `kabkota`, `kecamatan`, `desa` | |
| kode_induk | text FK wilayah, null untuk provinsi | |

Indeks pada `kode_induk` untuk dropdown berjenjang. Unik `(kode, tingkat)` sebagai target foreign key
`dpd`. CHECK: tingkat cocok dengan panjang kode (2/4/6/10 digit) dan `kode_induk` = awalan kode satu
tingkat di atasnya. Kode tidak pernah dihapus saat data diperbarui (WIL-01).

**dpd**
| Kolom | Tipe | Aturan |
| --- | --- | --- |
| kode_kabkota | text, unik | Harus bertingkat `kabkota` (D-16, WIL-03) |
| tingkat | text, selalu `kabkota` (CHECK) | Bersama `kode_kabkota` menjadi FK komposit ke `wilayah(kode, tingkat)`, sehingga database menjamin kode DPD adalah kab/kota |
| nama | text | Bawaan "DPD <nama kab/kota>" (D-48) |

**pengguna** — model autentikasi Laravel Rust (`Authenticatable`).
| Kolom | Tipe | Aturan |
| --- | --- | --- |
| id | uuid | UUIDv7 dari kunci `Uuid` pada `#[model]` |
| username | text unik | Huruf kecil (CHECK); 3–32 karakter a-z, 0-9, `.`, `_`, `-` (D-54) |
| password | text | Hash bcrypt bawaan Laravel Rust |
| remember_token | text null | Dibutuhkan `Authenticatable`; fitur "ingat saya" tidak dipakai |
| nama_tampilan | text | |
| role | text `admin`, `dpd` (CHECK) | |
| dpd_id | uuid FK dpd, null | Wajib jika `role = dpd`, kosong jika `admin` (CHECK) |
| aktif | boolean, bawaan true | |
| gagal_login, terkunci_sampai | int ≥ 0 bawaan 0, timestamptz null | OP-08, D-53; username yang tidak ada dihitung di cache |
| created_at, updated_at | timestamptz | |

**perangkat** — perangkat pos terdaftar (AUTH-05, D-76). Laravel Rust belum punya Sanctum, jadi hash
token disimpan di tabel ini.
| Kolom | Tipe | Aturan |
| --- | --- | --- |
| nama | text | Misalnya "Pos Utama"; tidak boleh kosong (CHECK) |
| aktif | boolean | Default true; belum dipakai (D-76) |
| terakhir_sinkron_at | timestamptz null | Diisi setiap permintaan API pos yang sah |
| token_hash | text unik | SHA-256 heksadesimal token sinkron; token asli hanya ditampilkan sekali |
| token_dicabut_at | timestamptz null | Token dicabut: API pos menolak; token baru mengosongkannya |

## Santri

**santri**
| Kolom | Tipe | Aturan |
| --- | --- | --- |
| nomor_santri | char(13) unik, null | Null hanya untuk impor yang belum lengkap (IMP-04) |
| nama | text | |
| jenis_kelamin | enum `L`, `P` | |
| tempat_lahir | text null | Null hanya data lama |
| tanggal_lahir | date null | Null hanya data lama "perlu dilengkapi" |
| pekerjaan | text null | |
| nik | varchar(16) null, CHECK 15 atau 16 angka (D-81) | Unik di antara santri yang belum dihapus lunak (indeks unik parsial, NIK-02) |
| status_nik | enum `belum_diisi`, `valid_lokal`, `terverifikasi_dukcapil` | NIK-04; CHECK `belum_diisi` tepat bila `nik` null |
| no_hp | text null | Wajib untuk santri baru, disimpan `08…` 10–13 angka (D-60) |
| email | text null | |
| foto_path | text null | `foto-santri/<uuid>.jpg` (atau `.png`) di disk privat `local`, bukan URL publik; 3:4, tinggi 400–800 px (D-60) |
| tanggal_masuk_pertama | date null | |
| dpd_pendaftar_id | uuid FK dpd null | DPD dari kode di nomor santri (kab/kota domisili), null bila belum ada (D-60) |
| jumlah_kedatangan_sebelumnya | int null, ≥ 0 | Null = "belum diisi" |
| perlu_cek_kedatangan | boolean | IMP-05 / OP-09; dihapus saat Admin menyimpan jumlah kedatangan sebelumnya (D-63) |
| persetujuan_at, persetujuan_oleh | timestamptz null, uuid FK pengguna null | PRIV-02; CHECK keduanya terisi atau keduanya null |
| nomor_lama, jenis_identitas_lama, nomor_identitas_lama | text null | Referensi data lama |
| deleted_at | timestamptz null | Hapus lunak (`SoftDeletes`); santri yang digabung (D-72) atau yang data pribadinya dihapus (D-101) |
| data_pribadi_dihapus_at | timestamptz null | Data pribadi dihapus atas permintaan (D-101); CHECK hanya terisi bila `deleted_at` terisi |

Indeks: `lower(nama), tanggal_lahir` untuk SAN-03; `tanggal_lahir` untuk pencarian sebagian nama
(D-61); `dpd_pendaftar_id`; `btrim(nomor_lama)` parsial untuk santri aktif ber-nomor lama
(impor ulang, D-71); `btrim(nomor_identitas_lama)` parsial untuk deteksi calon duplikat
(D-72). CHECK: nomor 13 angka, nama tidak kosong, `jumlah_kedatangan_sebelumnya` ≥ 0.

**urutan_nomor_santri** (D-58): PK (`tanggal` date, `kode_dpd` text FK `wilayah`, CHECK 4 digit),
`terakhir` int CHECK 1–999. Diambil dengan `INSERT … ON CONFLICT DO UPDATE … RETURNING` di dalam
transaksi pendaftaran agar urutan tanpa bentrok dan tanpa celah (SAN-02).

**domisili**
| Kolom | Tipe | Aturan |
| --- | --- | --- |
| santri_id | uuid FK santri | |
| kode_desa | text FK wilayah null | Null hanya data lama yang desanya belum cocok |
| kode_kabkota | text FK wilayah | Disalin dari desa untuk query laporan dan akses DPD |
| alamat_detail, rt, rw | text null | |
| berlaku_sejak | date | |
| berlaku_sampai | date null | Null = domisili terkini |

Satu domisili terkini per santri: indeks unik parsial `(santri_id) WHERE berlaku_sampai IS NULL`.
CHECK: `kode_kabkota` 4 angka, `kode_desa` 10 angka yang diawali `kode_kabkota`, `berlaku_sampai` ≥
`berlaku_sejak`. Indeks: `kode_kabkota` domisili terkini (cakupan DPD), `kode_desa`.
Koreksi alamat mengubah baris terkini; pindah domisili menutup baris terkini (`berlaku_sampai` =
tanggal pindah − 1 hari) dan menambah baris baru yang berlaku sejak tanggal pindah (D-62).

**calon_duplikat** (D-72): `santri_a_id`, `santri_b_id` FK santri (unik sebagai pasangan; CHECK
`santri_a_id < santri_b_id`), `alasan` enum `nama_tanggal_lahir`, `nik`, `status` enum `terbuka`,
`digabung`, `bukan_duplikat`, `diputuskan_oleh` FK pengguna null dan `diputuskan_at` null (CHECK:
terisi bersama, tepat bila status bukan `terbuka`). Indeks: `santri_b_id`; `created_at` parsial
untuk pasangan terbuka.

## Izin dan kedatangan

**izin**
| Kolom | Tipe | Aturan |
| --- | --- | --- |
| santri_id | uuid FK santri | |
| dpd_id | uuid FK dpd | |
| diterbitkan_oleh | uuid FK pengguna | |
| diterbitkan_at, kedaluwarsa_at | timestamptz | kedaluwarsa = terbit + 30 hari |
| status | enum `aktif`, `dipakai`, `dibatalkan` | Kedaluwarsa dihitung dari waktu, bukan disimpan |
| dibatalkan_oleh | uuid FK pengguna, null | Diisi bersama `dibatalkan_at` saat status `dibatalkan` |
| dibatalkan_at | timestamptz, null | |

Satu izin aktif per santri (D-73): *exclusion constraint* `(santri_id WITH =, tstzrange(diterbitkan_at, kedaluwarsa_at) WITH &&) WHERE status = 'aktif'`, agar izin yang sudah kedaluwarsa tidak menahan izin baru. Indeks `(dpd_id, diterbitkan_at)` dan `(diterbitkan_at)`.

**kamar** (D-77): `nomor` text tidak kosong, unik tanpa membedakan huruf besar/kecil (indeks unik
`lower(btrim(nomor))`); `jenis_kelamin` `L` atau `P` (CHECK); `aktif` boolean default true;
`created_at`, `updated_at` (indeks, cursor tarik pos). Tidak dihapus, hanya dinonaktifkan.

**kedatangan** — ID dibuat aplikasi pos.
| Kolom | Tipe | Aturan |
| --- | --- | --- |
| santri_id | uuid FK santri | |
| izin_id | uuid FK izin, unik | Satu izin untuk satu kedatangan |
| kamar_id | uuid FK kamar | Jenis kelamin kamar = jenis kelamin santri (dicek aturan) |
| domisili_id | uuid FK domisili | Domisili saat scan masuk (D-13) |
| waktu_masuk | timestamptz | Waktu kejadian di perangkat |
| waktu_keluar | timestamptz null | Null = kedatangan aktif; CHECK > waktu_masuk |
| dicatat_masuk_oleh, dicatat_keluar_oleh | uuid FK pengguna | Yang keluar terisi tepat bila `waktu_keluar` terisi |
| perangkat_id | uuid FK perangkat | Perangkat yang mencatat scan masuk |
| alasan_keluar_awal | text null | Alasan keluar kurang dari 7 × 24 jam setelah masuk (OP-01, D-79), paling panjang 500 karakter (D-80); permanen, tidak ditarik pos. CHECK hanya terisi (tidak kosong) bila `waktu_keluar` terisi |

Satu kedatangan aktif per santri: indeks unik parsial `(santri_id) WHERE waktu_keluar IS NULL`.
Tidak tumpang tindih: exclusion constraint pada `santri_id` dan `tstzrange(waktu_masuk,
waktu_keluar)` (butuh ekstensi `btree_gist`). Urutan dan status kedatangan dihitung, tidak disimpan.

**koreksi_kedatangan** (D-85): `id` uuid, `kedatangan_id`, `kolom` enum `waktu_masuk`, `waktu_keluar`,
`nilai_lama`, `nilai_baru` (timestamptz, CHECK berbeda), `alasan` text (tidak kosong, paling panjang
500 karakter), `oleh` FK pengguna, `created_at`, `updated_at`; indeks `(kedatangan_id, created_at)`.
Satu baris per kolom yang berubah. Permanen (D-35).

## Penitipan

**loker** (D-77): `kode` text unik, `jenis_kelamin` `L` atau `P`; CHECK kode `PA-` + minimal tiga
digit untuk `L` dan `PI-` untuk `P`; `created_at`, `updated_at` (indeks). Migrasi mengisi
`PA-001`…`PA-100` dan `PI-001`…`PI-100`; Admin menambah loker dengan nomor berikutnya. Tidak
dihapus.

**jenis_barang** — bisa dibuat aplikasi pos dengan ID buatan perangkat (D-78): `nama` text unik tanpa membedakan huruf besar/kecil
(indeks unik `lower(btrim(nama))`), tidak kosong; `created_at`, `updated_at` (indeks). Tidak dihapus;
Admin menambah dan mengganti nama di web (D-77). Jenis bernama sama dari pos digabung ke jenis yang sudah ada saat
sinkron; aplikasi pos menerima pemetaan ID lamanya.

**jenis_barang_alias** (D-78): `id` uuid PK (ID buatan perangkat yang digabung), `jenis_barang_id` FK
jenis_barang, `created_at`, `updated_at` (indeks, cursor tarik pos). Aksi yang memakai ID lama
dipetakan lewat tabel ini.

**penitipan** — ID dibuat aplikasi pos.
| Kolom | Tipe | Aturan |
| --- | --- | --- |
| kedatangan_id | uuid FK kedatangan, unik | |
| loker_id | uuid FK loker | Beberapa penitipan aktif boleh di loker yang sama (D-30) |
| kode_tanda_terima | text unik | Isi QR `TT-<kode>`, dibuat perangkat |
| dititipkan_at | timestamptz | |
| diambil_at | timestamptz null | Null = penitipan aktif |
| cara_ambil | enum `tanda_terima`, `kartu_santri` null | CHECK terisi tepat bila `diambil_at` terisi |

Penitipan boleh tidak ada: santri yang tidak menitipkan barang tidak punya penitipan (D-78). Indeks
parsial `(loker_id) WHERE diambil_at IS NULL` untuk status loker (TTP-05); `updated_at` (cursor).

**barang_titipan**: `id` dibuat aplikasi pos, `penitipan_id`, `jenis_barang_id`, `jumlah` int > 0,
`keterangan` text null (paling panjang 500 karakter, D-80). Perubahan barang ikut menggeser `updated_at` penitipannya, karena pos menarik
barang bersama penitipan.

**kejadian_penitipan** (D-85): `id` uuid (nanti bisa dibuat aplikasi pos), `penitipan_id`, `jenis` enum
`hilang`, `rusak`, `tidak_sesuai`, `keterangan` text (tidak kosong, paling panjang 500 karakter),
`dicatat_oleh` FK pengguna, `dicatat_at`, `created_at`, `updated_at`; indeks
`(penitipan_id, dicatat_at)`. Permanen (D-35).

## Sinkronisasi

**aksi_perangkat** — satu baris per aksi yang diterima dari aplikasi pos (OFF-02).
| Kolom | Tipe | Aturan |
| --- | --- | --- |
| id | uuid PK | Dibuat perangkat; kunci idempotensi |
| perangkat_id | uuid FK perangkat | |
| pengguna_id | uuid FK pengguna, null | Admin yang login di aplikasi pos; null bila ID kiriman tidak dikenal (aksi ditolak) |
| jenis | text | Misalnya `scan_masuk`, `penitipan`, `scan_keluar`, `pengambilan` |
| isi | jsonb | Data aksi |
| terjadi_at | timestamptz | Waktu di perangkat |
| status | enum `diterima`, `ditolak`, `ditinjau` | `ditinjau` = sudah ditangani Admin (D-83) |
| alasan_tolak | text null | Kode penolakan; CHECK kosong tepat bila `diterima` |
| hasil | jsonb null | Balasan untuk perangkat, misalnya `jenis_barang_id` final (D-78) |
| ditinjau_oleh | uuid FK pengguna, null | Admin yang menandai aksi sudah ditinjau (D-83) |
| ditinjau_at | timestamptz null | Waktu ditinjau |
| catatan_tinjau | text null | Catatan wajib Admin, tidak kosong, paling panjang 500 karakter. CHECK: ketiga kolom tinjauan terisi tepat bila status `ditinjau` |
| created_at, updated_at | timestamptz | Indeks `(status, created_at)` untuk daftar "perlu ditinjau" dan retensi |

Retensi (D-84): aksi `diterima` dihapus 6 bulan setelah `created_at`, aksi `ditinjau` 6 bulan setelah
`ditinjau_at`; aksi `ditolak` disimpan sampai ditinjau.

Aksi dengan `id` yang sudah ada dibalas dengan hasil yang tersimpan tanpa diproses ulang.

## Impor

**impor_batch**: `nama_file`, `oleh`, `status` enum `diproses`, `perlu_tinjau`, `selesai`, `gagal`
(file tidak terbaca; `alasan_gagal` wajib diisi), `file_path` null (file di disk privat, kosong setelah
dibaca), `jumlah_baris` null dan `baris_dibaca` (kemajuan), ringkasan jumlah
baru/diperbarui/gagal/perlu cek (D-64), `disimpan_at` timestamptz null (Admin menekan "Simpan ke
data santri"; batch tidak disimpan dua kali, D-70).

**impor_baris**: `batch_id`, `nomor_baris` (unik per batch), `data_mentah` jsonb null (isi file
apa adanya ditambah bagian `normal`: jenis kelamin, tanggal lahir, tahun lahir, tanda tanggal lahir
perlu dilengkapi, D-67; kunci kab/kota, D-69; dihapus untuk semua baris batch di akhir job
simpan, PRIV-05, D-71), `status` enum `terbaca` (belum dibuatkan santri), `baru`, `diperbarui`
(cocok dengan santri impor sebelumnya, D-71),
`gagal` (`pesan` berisi kode alasan, wajib), `perlu_cek` (`pesan` berisi kode alasan dipisah koma,
D-70), `pesan`, `santri_id` null.

**kunci_santri_dihapus**: `sidik` bytea primary key (HMAC-SHA256 dengan kunci aplikasi dari kunci
pencocokan D-71 santri yang data pribadinya dihapus), `created_at`. Tanpa ID santri dan tanpa
isian lain; disimpan selama aplikasi dipakai agar impor ulang tidak membuat santri itu kembali
(D-103). CHECK panjang sidik 32 byte. Mengganti `APP_KEY` membuat sidik lama tidak cocok lagi.

**pencocokan_kabkota**: `id` uuid, `teks_asli` text unik (huruf besar, tanda baca menjadi spasi,
spasi dirapikan), `kode_kabkota` FK wilayah null (null = masih di antrean manual), `diputuskan_oleh`
FK pengguna null (null = otomatis; CHECK: keputusan Admin selalu berkode). Satu keputusan berlaku
untuk semua baris dengan teks sama, lewat `data_mentah.normal.kabkota_kunci` (IMP-03, D-69).

## Log

**log_aktivitas** (D-56): tanpa data pribadi; tidak diubah atau dihapus kecuali oleh penghapusan
6 bulan (LOG-03).

| Kolom | Tipe | Aturan |
| --- | --- | --- |
| id | uuid | UUIDv7 |
| waktu | timestamptz | Waktu kejadian; untuk aksi pos, waktu di perangkat (LOG-02) |
| pengguna_id | uuid null | FK `pengguna`; pelaku. Null untuk login gagal dan perintah CLI |
| aksi | text | Kode stabil, misalnya `login_gagal`, `akun_dibuat` |
| entitas | text null | Jenis entitas, misalnya `pengguna`; CHECK terisi bersama `entitas_id` |
| entitas_id | uuid null | ID entitas yang terkena; login gagal menunjuk akun yang dicoba bila ada |
| alasan | text null | Kode kesalahan atau alasan yang diketik, tanpa data pribadi; untuk `laporan_diekspor` berisi nama laporan dan filter (kode wilayah, ID kamar, tanggal; D-88) |
| sumber | text | CHECK `web` atau `pos` |
| perangkat_id | uuid null | Hanya untuk `sumber = pos` (CHECK); FK ke `perangkat` (D-76) |
| created_at | timestamptz | Waktu diterima server |

Indeks: `waktu` (penghapusan dan urutan), (`pengguna_id`, `waktu`), (`aksi`, `waktu`),
(`entitas`, `entitas_id`).

## Database lokal aplikasi pos (SQLite)

Dikelola Rust dengan migrasi sendiri di `pos/src-tauri/migrations/` (pertama:
`0001_buat_tabel_lokal`, D-90; `0002_pengaturan_perangkat`, D-93; `0003_santri_id_antrean_aksi`). ID dan nama kolom sama dengan API tarik (misalnya
`jumlah_kedatangan_sistem`, `keluar_terakhir_at`) agar pemetaan sinkron sederhana. Tabel STRICT;
waktu disimpan sebagai teks RFC 3339 UTC.

| Tabel | Isi |
| --- | --- |
| `santri_ringkas` | id, nomor santri, nama, jenis kelamin, tanggal lahir, status NIK (tanpa NIK, D-91), jumlah kedatangan sebelumnya, jumlah kedatangan di sistem, waktu keluar terakhir |
| `foto_santri` | id santri, file foto; hanya santri dengan izin aktif atau kedatangan aktif (PRIV-06) |
| `izin_aktif` | id, santri, kedaluwarsa |
| `kedatangan_aktif` | kedatangan yang belum keluar, termasuk yang dibuat lokal |
| `penitipan_aktif`, `barang_titipan` | penitipan yang belum diambil beserta barangnya |
| `kamar`, `loker`, `jenis_barang` | master data; alias jenis barang dari server langsung diterapkan ke ID final, tanpa tabel alias (D-92) |
| `antrean_aksi` | aksi perangkat berurutan yang belum diterima server; kolom lokal `santri_id` (boleh kosong, tidak dikirim) menunjuk santri yang ditarik ulang bila aksi ditolak (D-93) |
| `perlu_ditinjau` | aksi yang ditolak server beserta alasannya |
| `sesi_lokal` | per akun Admin: username, nama tampilan, hash argon2id untuk login offline, batas berlaku 7 hari, jumlah gagal, dan kunci 15 menit (OP-13, D-93); baris yang lewat batas berlaku dihapus pada percobaan login berikutnya |
| `pengaturan_perangkat` | satu baris: alamat server, ID dan nama perangkat, waktu sinkron terakhir; token perangkat tidak di sini, melainkan di Windows Credential Manager (D-93) |
| `status_sinkron` | cursor `updated_at` terakhir per tabel |
