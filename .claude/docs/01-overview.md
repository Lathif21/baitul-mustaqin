# 01 · Overview

Sistem presensi dan administrasi santri Yayasan Pondok Pesantren Baitul Mukhlashin (pusat di Kab.
Malang). Plan ini ditulis per 29 November 2026 dan diperbarui 6 Desember 2026 untuk stack Laravel
Rust, Inertia + Vue, dan Tauri.

## Konteks

Pondok memakai model **mondok periodik**: santri datang ke pusat, tinggal 1–6 minggu, pulang, dan
boleh datang lagi setelah jeda minimal 1 bulan. Santri berasal dari seluruh Indonesia dan dikelola
per daerah oleh **DPD** (satu DPD per kabupaten/kota). Setiap kedatangan ke pusat wajib membawa
**izin digital** dari DPD domisilinya.

Sistem menggantikan pencatatan manual di Excel. Ada sekitar 44.000 data santri lama (1998–2016)
yang diimpor dari file `.xls`. Per periode, santri yang datang berjumlah puluhan hingga ratusan.

Sistem terdiri dari dua aplikasi:

- **Web** (Laravel Rust + Inertia + Vue): dipakai Admin dan DPD di browser untuk data santri, izin,
  master data, kartu, impor, laporan, dan log.
- **Aplikasi pos** (Rust + Tauri, tampilan Vue): aplikasi desktop di satu perangkat di pos scan
  pusat untuk scan masuk, scan keluar, penitipan barang, dan tanda terima. Bekerja tanpa internet
  dan menyinkronkan datanya ke server saat online.

Pengguna: **Admin** (pengurus pusat) dan **DPD** (pengurus daerah). Santri tidak memakai sistem.

## Istilah domain

Istilah domain ditulis dalam bahasa Indonesia, di kode maupun antarmuka. Istilah teknis
(repository, use case, controller) tetap bahasa Inggris. Kolom "Kode" adalah bentuk dasarnya:
`camelCase` untuk variabel dan fungsi di TypeScript, `snake_case` di Rust dan database,
`PascalCase` untuk struct, enum, dan komponen Vue (`Santri`, `KedatanganAktif`).

| Istilah | Kode | Arti |
| --- | --- | --- |
| Santri | `santri` | Orang yang terdaftar di pondok, putra atau putri. |
| Jenis kelamin | `jenisKelamin` | `L` (putra) atau `P` (putri). Menentukan kamar dan loker. |
| Nomor santri | `nomorSantri` | Identitas unik 13 digit, lihat aturan di bawah. Isi QR kartu. |
| Pusat | `pusat` | Pondok pusat di Kab. Malang, satu-satunya tempat santri mondok. |
| DPD | `dpd` | Pengurus daerah, satu per kabupaten/kota, kode = kode kab/kota. |
| Admin | `admin` | Pengurus pusat. Akses penuh. |
| Web | `web` | Aplikasi Laravel Rust untuk Admin dan DPD. |
| Aplikasi pos | `pos` | Aplikasi desktop di pos scan pusat. Bekerja offline. |
| Perangkat | `perangkat` | Komputer pos yang didaftarkan Admin dan punya token sinkron. |
| Wilayah | `wilayah` | Provinsi, kab/kota, kecamatan, desa/kelurahan berkode Kemendagri. |
| Domisili | `domisili` | Alamat santri dengan tanggal berlaku. Disimpan sebagai riwayat. |
| Pindah domisili | `pindahDomisili` | Alamat baru; alamat lama ditutup dan masuk riwayat. |
| Koreksi alamat | `koreksiAlamat` | Memperbaiki salah ketik tanpa membuat riwayat baru. |
| Izin | `izin` | Izin digital dari DPD untuk satu kedatangan. |
| Kedatangan | `kedatangan` | Satu periode mondok, dari scan masuk sampai scan keluar. |
| Scan masuk / keluar | `scanMasuk` / `scanKeluar` | Pencatatan awal dan akhir kedatangan, di aplikasi pos. |
| Kedatangan aktif | `kedatanganAktif` | Kedatangan yang belum di-scan keluar. Santri "di pondok". |
| Jeda | `jeda` | Waktu sejak scan keluar terakhir. Minimal 1 bulan. |
| Urutan kedatangan | `urutanKedatangan` | Kedatangan sebelumnya + kedatangan di sistem. |
| Status kedatangan | `statusKedatangan` | "Ke-1" sampai "Ke-10", lalu "Sering" mulai kedatangan ke-11. |
| Kedatangan sebelumnya | `jumlahKedatanganSebelumnya` | Jumlah dari data lama. Kosong = "belum diisi". |
| Kamar | `kamar` | Master data, putra atau putri. Dipilih saat scan masuk. |
| Loker | `loker` | 100 putra (`PA-001`…`PA-100`), 100 putri (`PI-001`…`PI-100`). |
| Penitipan | `penitipan` | Barang yang wajib dititipkan selama satu kedatangan. |
| Jenis barang | `jenisBarang` | Dropdown yang bisa ditambah langsung dari form. |
| Tanda terima | `tandaTerima` | Struk cetak ber-QR sebagai bukti penitipan. |
| Kejadian penitipan | `kejadianPenitipan` | Catatan barang hilang, rusak, atau tidak sesuai. |
| Kartu santri | `kartuSantri` | Kartu PVC ber-QR. Judul "Kartu Santri" / "Kartu Santriwati". |
| Validasi NIK lokal | `validasiNikLokal` | Cek NIK terhadap wilayah, tanggal lahir, jenis kelamin. |
| Calon duplikat | `calonDuplikat` | Dua data santri yang mungkin orang yang sama. |
| Aturan bersama | `aturanBersama` | Aturan domain yang dijalankan di server dan di aplikasi pos. |
| Aksi perangkat | `aksiPerangkat` | Satu aksi dari aplikasi pos yang dikirim ke server, ber-ID unik. |
| Sinkronisasi | `sinkronisasi` | Aplikasi pos mengirim aksi perangkat dan menarik data terbaru. |
| Log aktivitas | `logAktivitas` | Catatan siapa melakukan apa. Disimpan 6 bulan. |

### Nomor santri

Format `YYMMDDKKKKNNN` (13 digit):

- `YYMMDD`: tanggal pendaftaran. Untuk data lama: tanggal masuk dari Excel.
- `KKKK`: kode DPD (kode kab/kota Kemendagri). Didaftarkan DPD: kode DPD itu. Didaftarkan Admin
  atau data lama: kab/kota domisili saat pendaftaran.
- `NNN`: urutan per tanggal per DPD, mulai `001`.

Nomor tidak pernah berubah (juga saat pindah domisili), tidak pernah dipakai ulang, dan hanya dibuat
oleh server. Contoh: `2611293517001`.

## Decision log

Keputusan final. Mengubahnya berarti menambah entri baru, lihat `05-roadmap.md`.

| ID | Keputusan |
| --- | --- |
| D-01 | Presensi = kedatangan ke pusat (scan masuk dan scan keluar), bukan presensi kegiatan harian. |
| D-02 | Durasi kedatangan 1–6 minggu. Dashboard memberi notifikasi H-1 dan hari H saat 6 minggu tercapai. |
| D-03 | Jeda minimal 1 bulan dihitung dari scan keluar. Scan masuk sebelum jeda terpenuhi ditolak. |
| D-04 | Penolakan jeda tidak bisa dilewati. Admin boleh mengedit data kedatangan sebelumnya (wajib alasan, tercatat). |
| D-05 | Status kedatangan dihitung dari jumlah kedatangan: ke-1 s.d. ke-10, ke-11 dst. "Sering". |
| D-06 | Scan keluar wajib; tidak ada "tandai keluar manual". Kedatangan tanpa scan keluar tetap aktif. |
| D-07 | Scan masuk saat masih di pondok ditolak dengan notifikasi dan aksi edit kedatangan aktif. |
| D-08 | Santri lupa kartu dicari dengan nomor santri, atau nama + tanggal lahir. |
| D-09 | Kamar dari master data, dipisah putra/putri, dipilih saat scan masuk, tidak bisa pindah selama kedatangan. |
| D-10 | Riwayat penghuni kamar bisa dicari per waktu (presisi jam:menit) dan per rentang. Semua input waktu presisi menit. |
| D-11 | Wilayah memakai kode Kemendagri, diimpor ke database (bukan dipanggil dari API saat runtime). |
| D-12 | Domisili disimpan sebagai riwayat; ada aksi pindah domisili dan koreksi alamat. Kartu tidak perlu dicetak ulang. |
| D-13 | Laporan bertanggal memakai domisili saat kedatangan; laporan tanpa rentang memakai domisili terkini. |
| D-14 | Field santri: nomor santri, NIK, nama, jenis kelamin, tempat & tanggal lahir, pekerjaan, domisili, tanggal masuk pertama, no. HP, email (opsional), foto, jumlah kedatangan sebelumnya. Tidak ada data wali dan status santri. |
| D-15 | Nomor santri 13 digit sesuai format di atas; nomor lama dari Excel hanya disimpan sebagai referensi. |
| D-16 | DPD = kab/kota (1:1). DPD punya akun, dibuat Admin, dan melihat santri berdasarkan domisili terkini. |
| D-17 | DPD bisa mendaftarkan santri baru dari wilayahnya; Admin juga bisa. |
| D-18 | Izin digital dari DPD wajib di setiap kedatangan, termasuk santri Kab. Malang. Tanpa izin berlaku, scan masuk ditolak. |
| D-19 | Izin berlaku untuk satu scan masuk dan kedaluwarsa 30 hari setelah terbit jika tidak dipakai. |
| D-20 | DPD tidak bisa menerbitkan izin untuk santri yang masih di pondok; jika jeda belum terpenuhi, DPD melihat tanggal paling awal boleh masuk. |
| D-21 | NIK wajib untuk santri baru. Santri lama wajib melengkapi NIK sebelum izin berikutnya bisa terbit. |
| D-22 | Verifikasi NIK tahap 1 = validasi lokal. Verifikasi Dukcapil menyusul setelah PKS dengan Ditjen Dukcapil. |
| D-23 | Kartu santri: nama, nomor santri, TTL, jenis kelamin, alamat lengkap (dipecah per wilayah), pekerjaan, foto, QR berisi nomor santri. Cetak satuan. Kartu hilang tidak ditangani sistem. |
| D-24 | Desain kartu putra sama dengan kartu santriwati, judul "Kartu Santri". Kartu prototype yang ada tidak beredar. |
| D-25 | Foto: upload file atau ambil dari kamera, crop 3:4, foto harus jelas. |
| D-26 | Barang (dompet, HP, dll.) wajib dititipkan saat masuk, dicatat dengan jenis barang + detail, tanpa foto barang. |
| D-27 | Tanda terima dicetak saat penitipan. Barang hanya diambil saat scan keluar, oleh santri sendiri, dengan scan QR tanda terima. |
| D-28 | Tanda terima hilang: pengambilan memakai QR kartu santri, tercatat "tanpa tanda terima". |
| D-29 | Scan keluar ditolak selama barang belum dikonfirmasi dikembalikan. |
| D-30 | Satu santri satu loker. Jika loker sejenis penuh, satu loker boleh dipakai bersama; sistem menyarankan loker paling sepi. |
| D-31 | Kejadian penitipan (hilang, rusak, tidak sesuai) dicatat per penitipan. |
| D-32 | Role hanya Admin dan DPD. Setiap petugas punya akun sendiri. |
| D-33 | Laporan Excel: Laporan Pusat, Laporan Daerah, Laporan Penitipan, Riwayat Kamar. Rentang 1 minggu atau 1 bulan. |
| D-34 | Laporan Daerah tanpa rentang waktu = semua santri terdaftar di wilayah terpilih; minimal satu kab/kota wajib dipilih. |
| D-35 | Log aktivitas disimpan 6 bulan bergulir, lalu terhapus otomatis. Riwayat data (domisili, kedatangan, koreksi) permanen. |
| D-36 | Diganti oleh D-43. (Sebelumnya: mode offline di browser satu perangkat pusat.) |
| D-37 | Impor data lama: kolom jumlah kedatangan dipakai; yang kosong = "belum diisi" dan bisa diisi manual. Impor bisa dijalankan ulang. |
| D-38 | Impor: nilai jumlah kedatangan yang tidak masuk akal ditandai untuk dicek; calon duplikat tidak digabung otomatis. |
| D-39 | Perangkat: scanner QR 2D USB (mode keyboard) dan printer struk thermal. |
| D-40 | Diganti oleh D-42. (Sebelumnya: SvelteKit + TypeScript.) |
| D-41 | Privasi mengikuti UU No. 27/2022 (UU PDP), termasuk persetujuan santri atas pengolahan datanya. |
| D-42 | Diganti oleh D-49. (Sebelumnya: web dan server Laravel PHP dengan Inertia + Vue, PostgreSQL.) |
| D-43 | Scan masuk, scan keluar, penitipan, pengambilan, dan tanda terima dijalankan di aplikasi pos: aplikasi desktop Rust (Tauri) dengan tampilan Vue, offline-first, di satu perangkat pusat, sinkron ke server Laravel. |
| D-44 | Lint dan format TypeScript/Vue memakai Vite+ (oxlint dan oxfmt lewat `vp check`) bawaan starter kit Laravel Vue, bukan ESLint dan Prettier; batas kode di `CLAUDE.md` disetel di konfigurasinya. |
| D-45 | Diganti oleh D-52. (Sebelumnya: kode teknis lintas fitur, seperti port `Transaksi` dan `ModelDasar`, di `web/app/Bersama/`.) |
| D-47 | Data wilayah dimuat dari konversi Kepmendagri No. 300.2.2-2430 Tahun 2025 oleh `cahyadsn/wilayah` (MIT), dipatok ke satu commit dan disimpan sebagai CSV di `web/database/data/`; tes memeriksa jumlah per tingkat terhadap total keputusan. Kemendagri hanya menerbitkan PDF. |
| D-48 | DPD tidak dibuat massal untuk semua kab/kota. Admin membuat DPD saat membuat akun DPD pertama untuk kab/kota itu, dengan nama bawaan "DPD <nama kab/kota>". |
| D-49 | Web dan server: Laravel Rust (`laravel-rust`) dengan Inertia + Vue (TypeScript); database PostgreSQL. Server dan aplikasi pos satu bahasa, sehingga aturan bersama ditulis sekali di crate `crates/aturan/` dan dipakai keduanya. |
| D-50 | Dependensi dan penyimpanan dijaga kecil: versi Laravel Rust dikunci (`=0.2.0`) dan dinaikkan dengan sengaja; crate seminimal mungkin dengan fitur yang perlu saja; build rilis dioptimalkan ukurannya (LTO, strip, `panic = "abort"`); folder build Cargo di luar repositori. |
| D-51 | Akun: Admin pertama dibuat lewat perintah yang membuat password acak dan menampilkannya sekali; sesi web berakhir setelah 12 jam tanpa aktivitas; setelah reset oleh Admin, pengguna tidak wajib mengganti password; scheduler (penghapusan log) berjalan di staging dan produksi. |
| D-52 | Kode teknis yang dipakai banyak fitur dan bukan konsep domain (`KodeKesalahan`, `GalatPenyimpanan`) tinggal di `web/src/bersama/`, tanpa Laravel. Konsep domain bersama tetap di fitur pemiliknya. |
| D-53 | Kunci akun (OP-08) berlaku per username, juga untuk username yang tidak ada (hitungannya disimpan di cache 30 hari), dan memakai pesan yang sama sehingga keberadaan akun tidak bisa ditebak. Username tidak peka huruf besar. Akun nonaktif mendapat pesan yang sama dengan password salah. |
| D-54 | Kelola akun (AUTH-02): Admin mengetik password akun baru dan password reset, minimal 10 karakter, dengan konfirmasi. Username 3–32 karakter: huruf kecil, angka, titik, garis bawah, atau strip. Akun DPD dibuat dengan memilih kab/kota; DPD kab/kota itu dibuat otomatis bila belum ada. Admin tidak bisa menonaktifkan akunnya sendiri maupun Admin aktif terakhir. Akun yang dinonaktifkan langsung keluar dari sesi web; reset password membuka kunci akun. |
| D-55 | Akses server (AUTH-03, AUTH-04, PRIV-03): fitur pusat berada di grup rute khusus Admin (`rute_pusat`, DPD mendapat 403). Data santri dibaca dan ditulis lewat `CakupanWilayah` pengguna yang login (Admin: semua; DPD: kab/kota DPD-nya), yang wajib diteruskan ke setiap query repositori santri; santri di luar cakupan mendapat 404. Mekanismenya dibuat di Langkah 1; setiap tugas santri di Langkah 2 memakainya dan menyertakan tes 404 untuk santri di luar wilayah. |
| D-56 | Log aktivitas (LOG-01 s.d. LOG-04): entri ditulis dalam transaksi yang sama dengan aksinya. Login gagal tidak punya pelaku (`pengguna_id` null); entitasnya menunjuk ID akun yang dicoba bila username itu ada, dan teks username tidak pernah disimpan; alasan berupa kode (`kredensial_salah`, `akun_terkunci`). Akun yang dibuat lewat perintah `akun:buat-admin` dicatat tanpa pelaku. Penghapusan entri berumur lebih dari 6 bulan kalender berjalan setiap hari pukul 02.00 WIB (19.00 UTC) lewat scheduler, di satu server saja. Halaman `/log` khusus Admin: filter pengguna (pelaku atau akun yang terkena), aksi, dan rentang tanggal WIB; 50 entri per halaman; tanpa ubah atau hapus. Aksi fitur lain dicatat oleh tugasnya masing-masing. |
| D-57 | Tampilan (UI-02): format tanggal dan waktu ada sekali di `packages/ui` (`formatTanggal`, `formatWaktu`, `formatTanggalWaktu`, `bacaTanggal`) dan dipakai web serta pos; WIB dihitung sebagai selisih tetap +07.00. Isian tanggal memakai komponen bersama `IsianTanggal` (teks `DD-MM-YYYY`, dikirim ke server sebagai `YYYY-MM-DD`), bukan isian tanggal bawaan peramban. Halaman setelah login memakai satu layout dengan menu sesuai role dari props bersama `pengguna` (nama tampilan dan penanda Admin saja); halaman kesalahan berbahasa Indonesia per kode status. |
| D-58 | Nomor santri (SAN-02): `YYMMDD` pendaftaran baru adalah tanggal WIB saat santri disimpan. Urutan `NNN` diambil dengan satu `INSERT … ON CONFLICT DO UPDATE … RETURNING` di dalam transaksi pendaftaran, sehingga pendaftaran bersamaan menunggu giliran dan pendaftaran yang batal tidak meninggalkan celah. Urutan paling banyak 999 per tanggal per DPD; sesudahnya penyimpanan ditolak dengan kode `urutan_nomor_habis` (juga dijaga CHECK di database). `kode_dpd` mengacu ke `wilayah`, bukan `dpd`, karena data lama memakai kab/kota domisili. Aturan nomor tinggal di fitur santri server sampai crate aturan bersama dibuat (Langkah 5). |
| D-59 | Validasi NIK (NIK-01, NIK-02, NIK-04): NIK yang lolos berstatus `valid_lokal`. Semua bagian yang tidak cocok disebut sekaligus: kecamatan (digit 1–6 harus kode kecamatan di data wilayah), tanggal lahir (`DDMMYY`, dua digit terakhir tahun), dan jenis kelamin (tanggal + 40 untuk perempuan); nomor urut digit 13–16 tidak diperiksa. NIK yang sudah dipakai santri lain ditolak; petunjuk ke santri pemiliknya hanya diberikan bila `CakupanWilayah` pengguna mencakup kab/kota domisili santri itu. NIK santri yang sedang diubah tidak dianggap terpakai. NIK tidak pernah tampil di log atau pesan kesalahan. |
| D-60 | Pendaftaran santri (SAN-01, FOTO-01/02, PRIV-02, PRIV-04): santri, domisili pertama, nomor santri, dan entri log `santri_dibuat` tersimpan dalam satu transaksi; semua isian yang salah dilaporkan sekaligus. Domisili dipilih bertingkat sampai desa; DPD hanya bisa memilih kab/kota-nya sendiri (server menolak yang lain), Admin bebas. Nomor santri memakai kab/kota domisili; `dpd_pendaftar_id` adalah DPD kab/kota itu, atau null bila belum ada. No. HP harus nomor seluler Indonesia (`08…`, `628…`, atau `+628…`, boleh berspasi atau bertanda hubung), disimpan sebagai `08…` dengan 10–13 angka. Persetujuan dicentang dengan teks "Santri menyetujui data pribadinya diolah untuk keperluan Baitul Mustaqin" dan disimpan dengan waktu dan pencatatnya. Foto wajib (OP-05): dipilih dari file atau kamera, di-crop 3:4 di peramban menjadi JPEG 600 × 800 px; server menerima JPEG/PNG maksimal 1 MB, membaca ukurannya dari header file, dan menolak yang bukan 3:4 atau tingginya di luar 400–800 px. Foto disimpan di disk privat dengan nama acak (`foto-santri/<uuid>`), dihapus lagi bila penyimpanan santri gagal, dan hanya keluar lewat `/santri/{id}/foto` untuk Admin atau DPD yang wilayahnya mencakup santri itu (selain itu 404). Setelah tersimpan, formulir kosong lagi dengan pesan nomor santri; petunjuk NIK-02 berupa pesan sampai profil santri ada (SAN-05). |
| D-61 | Pencarian santri di web (SAN-03): satu kotak menerima nomor santri (13 angka), NIK (16 angka), atau sebagian nama minimal 2 huruf yang wajib disertai tanggal lahir persis; nama dicocokkan sebagian tanpa peduli huruf besar/kecil. Kata kunci dikirim lewat POST dan disimpan di sesi server, tidak pernah di URL; halaman hasil menjalankan ulang pencarian dengan cakupan wilayah saat itu. Hasil paling banyak 50 santri, tanpa santri yang dihapus lunak. Setiap hasil menaut ke ringkasan baca-saja `/santri/{id}` (foto, nomor, nama, jenis kelamin, tempat dan tanggal lahir, status NIK, domisili; tanpa NIK dan no. HP) yang menjawab 404 di luar cakupan (D-55); SAN-05 memperluasnya menjadi profil. |
| D-62 | Pindah domisili dan koreksi alamat (SAN-04): pindah memakai tanggal pindah (bawaan hari ini WIB, boleh di masa lalu, tidak di masa depan, dan harus setelah `berlaku_sejak` domisili terkini); domisili lama ditutup dengan `berlaku_sampai` = tanggal pindah − 1 hari dan domisili baru menjadi terkini. Desa tujuan pindah bebas, juga bagi DPD: formulir memperingatkan DPD bila kab/kota tujuan di luar wilayahnya, dan setelah tersimpan santri itu tidak lagi terlihat olehnya (404, D-55). Koreksi alamat mengubah desa, alamat, RT, dan RW domisili terkini tanpa riwayat baru dan tanpa mengubah tanggal berlakunya; DPD hanya bisa memilih desa di kab/kota-nya. Keduanya satu transaksi dengan entri log `domisili_dipindah` atau `alamat_dikoreksi` (ID santri saja), dan baris domisili terkini dikunci selama transaksi. Formulir ada di `/santri/{id}/domisili/pindah` dan `/santri/{id}/domisili/koreksi`; pilihan wilayah bertingkatnya dikirim lewat header `X-Pilihan-Wilayah`, bukan query string, agar URL berisi ID santri tidak membawa bagian alamatnya. Riwayat domisili tampil di ringkasan santri sampai profil dibuat (SAN-05). |
| D-63 | Profil santri dan kedatangan sebelumnya (SAN-05, SAN-06, NIK-02): profil di `/santri/{id}` menggantikan ringkasan dan menampilkan semua field D-14, termasuk NIK dan no. HP, bagi Admin dan DPD dalam cakupan (D-55). Sampai tabel kedatangan ada (Langkah 5), status kedatangan dihitung dari jumlah kedatangan sebelumnya saja ("belum diisi" = 0; 0 = "Belum pernah datang"), dan bagian kedatangan aktif serta riwayat kedatangan menyatakan belum ada kedatangan di sistem; aturan status pindah ke `crates/aturan` di Langkah 5. Hanya Admin yang mengisi atau mengoreksi jumlah kedatangan sebelumnya, di `/santri/{id}/kedatangan-sebelumnya`: kosong = "belum diisi", setiap penyimpanan menghapus `perlu_cek_kedatangan` dan tercatat di log `kedatangan_sebelumnya_diubah` (ID santri saja). Nilai di atas batas wajar OP-09 diperingatkan tetapi tetap bisa disimpan. Daftar santri di `/santri`: santri dalam cakupan, urut nomor santri, 50 per halaman, dengan filter "belum diisi"; query string hanya berisi `belum_diisi` dan `halaman`. NIK yang sudah dipakai santri dalam cakupan pengguna menaut ke profil pemiliknya; ID pemilik dibawa lewat flash sesi, bukan URL. |
| D-64 | Impor data lama, pembacaan file (IMP-01): Admin mengunggah `.xls`/`.xlsx` (maks. 10 MB) di `/impor`; file disimpan di disk privat dan dibaca job antrean `impor.baca_file`, lalu dihapus (PRIV-05). Asumsi tata letak, sampai gladi file asli: tanpa baris judul; enam kolom depan urutannya tetap (nomor lama, nama, jenis kelamin, tempat lahir, tanggal lahir, kab/kota teks); empat isian ekor dikenali dari polanya: sel tanggal atau 8 angka (`DDMMYYYY` dicoba dulu, lalu `YYYYMMDD`, tahun 1980–tahun ini) = tanggal masuk, 1–3 angka = jumlah kedatangan, 6–20 angka = nomor identitas, kata jenis (KTP, NIK, SIM, KK, PASPOR, KITAS, KARTU PELAJAR) = jenis identitas; teks lain diabaikan. Baris kosong dilewati; baris tanpa nama atau dengan isian ekor ganda gagal dengan kode alasan. `impor_batch` mendapat `file_path`, `jumlah_baris`, `baris_dibaca`, `alasan_gagal`, dan status `gagal` (file tidak terbaca); `impor_baris` mendapat status `terbaca` (sebelum normalisasi). Halaman kemajuan memuat ulang tiap 2 detik selama file belum selesai dibaca; nama file hanya tampil di halaman, log mencatat ID batch saja. |
| D-65 | NIK dengan kode kecamatan lama (menjawab OP-18): NIK-01 tetap menolaknya. Dari impor, NIK seperti itu disimpan sebagai identitas lama dan santri ditandai "NIK perlu dilengkapi" (IMP-06). Penerimaan manual oleh Admin dengan alasan wajib belum dibangun; dibahas lagi bila gladi impor menemukan banyak kasus. |
| D-66 | Tampilan web (UI-01, UI-04): hijau-putih khas pondok dengan kontras tinggi (teks utama dan teks redup ≥ 7:1 di atas putih, label status ≥ 4,5:1), huruf Plus Jakarta Sans yang di-host sendiri (`@fontsource-variable/plus-jakarta-sans`), ukuran dasar 17px, sasaran sentuh ≥ 44px, ikon `lucide-vue-next` selalu disertai teks, dan menu samping yang menjadi tombol "Menu" di layar kecil. Warna dan class komponen (tombol, isian, kartu, tabel, label status) ada sekali di `packages/ui/src/tema.css` agar aplikasi pos memakai tampilan yang sama. Beranda berisi sapaan dengan hari dan tanggal WIB, cari cepat nomor santri atau NIK (memakai pencarian D-61, lewat POST), dan pintasan; ringkasan angkanya D-68. |
| D-67 | Normalisasi data lama (IMP-02), dijalankan oleh job pembaca yang sama dan disimpan di `data_mentah.normal`: tanggal lahir dibaca `DDMMYYYY` lalu `YYYYMMDD`, boleh dengan pemisah `-`, `/`, `.` dan hari/bulan satu digit, tahun 4 digit 1900 sampai hari ini (batas 1980 hanya untuk tanggal masuk). Tanggal lahir yang hanya tahun, kosong, atau tidak terbaca menjadi "perlu dilengkapi" (tanggal kosong, tahunnya disimpan bila ada); santri tetap bisa dibuat. Jenis kelamin dirapikan ke `L` (L, LK, LAKI, LAKI-LAKI, PRIA) atau `P` (P, PR, PEREMPUAN, WANITA, W); bila tidak dikenal, dibaca dari penanda tanggal NIK 16 angka berjenis NIK/KTP atau tanpa jenis (bukan KK); bila tetap tidak ada, baris gagal `jenis_kelamin_tidak_dikenal`. |
| D-68 | Ringkasan beranda (menjawab OP-19), semuanya dibatasi `CakupanWilayah` (D-55) dan tanpa santri yang dihapus lunak: total santri dengan putra/putri; santri baru didaftarkan bulan ini (bulan WIB) dengan pembanding bulan lalu; satu angka "data belum lengkap" (tanpa foto, tanpa NIK, atau kedatangan sebelumnya belum diisi) yang menaut ke filter baru "belum lengkap" di daftar santri (`/santri?belum_lengkap=true`); grafik pendaftaran santri baru Januari–Desember per tahun, dengan pilihan tahun dari tahun santri baru pertama sampai tahun ini (`?tahun=`, tahun di luar pilihan memakai tahun ini); 5 wilayah dengan santri terbanyak (Admin per kab/kota, DPD per kecamatan); 5 santri baru terakhir; dan 5 aktivitas log terakhir (waktu, pelaku, aksi; tanpa entitas) untuk Admin saja. Santri baru = santri yang tidak dibuat oleh impor (tidak ada `impor_baris` berstatus `baru` atau `perlu_cek` yang menunjuknya; keduanya membuat santri, D-70); data lama tetap terhitung di total, putra/putri, belum lengkap, dan sebaran. Kedatangan aktif, peringatan 6 minggu (KED-05), dan izin aktif ditambahkan setelah fiturnya ada. |
| D-69 | Pencocokan kab/kota data lama (IMP-03), dijalankan job pembaca setelah baris dinormalisasi: teks dirapikan menjadi kunci (huruf besar, tanda baca menjadi spasi). Kecocokan pasti diterapkan otomatis: awalan KAB/KABUPATEN atau KOTA/KOTAMADYA/KODYA menentukan jenis, kata ADMINISTRASI diabaikan; tanpa awalan, satu-satunya kab/kota bernama sama, atau kabupatennya bila ada kabupaten dan kota bernama sama ("MALANG" = Kabupaten Malang). Teks lain masuk antrean manual di `/impor/kabkota`: Admin memilih dari 3 saran terdekat (jarak edit) atau dari semua kab/kota per provinsi. Keputusan otomatis maupun manual bisa dikoreksi Admin; santri yang sudah dibuat tidak ikut pindah (itu pindah domisili). Keputusan tidak dicatat di log aktivitas (LOG-01 tidak memintanya); `diputuskan_oleh` mencatat Admin yang memutuskan. |
| D-70 | Penyimpanan data lama menjadi santri (IMP-04 s.d. IMP-06): Admin menekan "Simpan ke data santri" di halaman kemajuan batch setelah pembacaan selesai dan semua kab/kota batch itu cocok (IMP-03); job antrean `impor.simpan_santri` menyimpan tiap baris dalam transaksinya sendiri, urut tanggal masuk, kab/kota, nomor lama (angka dibanding sebagai angka), lalu nama, dan `impor_batch.disimpan_at` mencegah batch disimpan dua kali. Santri lama tanpa persetujuan (OP-04), foto, dan no. HP; domisili hanya kab/kota (desa kosong) yang berlaku sejak tanggal masuk pertama, atau tanggal impor bila kosong; DPD pendaftar dari kab/kota. Nomor santri dari tanggal masuk + kab/kota; tanpa tanggal masuk santri dibuat tanpa nomor. Baris tanpa teks kab/kota gagal (`kabkota_kosong`) dan tidak dibuatkan santri. NIK lama (jenis NIK, KTP, atau kosong) dipakai bila kecamatannya ada dan jenis kelamin serta bagian tanggal lahir yang diketahui cocok (hanya tahun: tahunnya saja; tak terbaca: tidak dicek); selain itu, atau bila NIK sudah dipakai santri lain, disimpan sebagai identitas lama dan santri "NIK perlu dilengkapi". Tanggal lahir yang hanya tahun disimpan kosong. Baris berstatus `perlu_cek` (kode alasan di `pesan`) bila tanpa nomor santri, jumlah kedatangan di atas batas OP-09, atau NIK perlu dilengkapi; batch lalu `perlu_tinjau` (ada baris gagal atau perlu cek) atau `selesai`. Satu entri log `impor_disimpan` per batch, bukan `santri_dibuat` per santri. |
| D-71 | Impor ulang data lama (IMP-07): sebelum membuat santri, baris dicocokkan dengan santri yang dibuat oleh impor sebelumnya (ada `impor_baris` yang menunjuknya; santri yang didaftarkan manual tidak pernah dicocokkan). Kunci: nomor lama + nama + tanggal lahir, atau nama + tanggal lahir bila nomor lama kosong; longgar pada penulisan (spasi di tepi dibuang, spasi ganda dirapatkan, huruf besar/kecil diabaikan). Baris yang cocok berstatus `diperbarui` dan hanya mengisi kolom yang masih kosong (nomor santri, tempat/tanggal lahir, NIK atau identitas lama, tanggal masuk pertama, DPD pendaftar, jumlah kedatangan sebelumnya); isian yang sudah ada, termasuk koreksi Admin, dan domisili tidak berubah. Kode alasan perlu cek dihitung ulang untuk santri itu. `data_mentah` seluruh baris batch dihapus di akhir job simpan (PRIV-05). Halaman kemajuan meringkas santri baru, diperbarui, perlu dicek, dan gagal, serta mendaftar baris perlu dicek dengan alasannya dan tautan ke profil santri. |
| D-72 | Calon duplikat dan penggabungan (SAN-07, menjawab OP-10). Pasangan dicatat di `calon_duplikat` saat santri dibuat (pendaftaran web, job simpan impor) atau dilengkapi impor ulang, dan sekali saat migrasi untuk santri yang sudah ada; alasan `nama_tanggal_lahir` (nama dibanding longgar seperti D-71, tanggal lahir terisi dan sama) atau `nik` (NIK satu santri sama dengan nomor identitas lama santri lain; dua identitas lama yang sama tidak dianggap calon duplikat). Pasangan yang sudah diputuskan tidak dibuka lagi. Daftar `/santri/duplikat` untuk Admin dan DPD; DPD hanya melihat pasangan yang kedua santrinya berdomisili terkini di wilayahnya. Hanya Admin yang memutuskan: "bukan duplikat" menutup pasangan (log `calon_duplikat_ditolak`); "gabungkan" mempertahankan santri pilihan Admin, menghapus lunak santri lain (nomornya tetap miliknya, tidak dipakai ulang), mengisi kolom kosong santri yang dipertahankan dari santri lain tanpa menimpa (NIK, data diri, foto, persetujuan, data lama, kedatangan sebelumnya), memindahkan `impor_baris` santri lain ke santri yang dipertahankan dengan status `diperbarui` (agar impor ulang memperbaruinya dan beranda D-68 tetap menghitung santri web sebagai santri baru), dan menutup pasangan terbuka lain dari santri yang dihapus; log `santri_digabung` dengan ID santri yang dihapus sebagai alasan. Nomor santri dan domisili santri yang dipertahankan tidak berubah; riwayat domisili santri yang dihapus tetap padanya. |
| D-73 | Izin DPD (IZN-01 s.d. IZN-03): Admin dan DPD (untuk santri yang berdomisili terkini di wilayahnya) menerbitkan dan membatalkan izin di profil santri (`/santri/{id}/izin`). Izin dicatat atas DPD kab/kota domisili terkini santri; penerbitan ditolak, berurutan, bila santri di pondok, ada izin aktif, NIK belum valid (NIK-03, tautan "Lengkapi NIK" D-74), atau DPD kab/kota itu belum ada. Peringatan jeda memakai usulan OP-02 dan menampilkan tanggal paling awal boleh masuk. Sampai tabel kedatangan ada (Langkah 5), keadaan kedatangan dibaca lewat port yang menjawab "tidak di pondok, belum pernah keluar"; aturan jeda ada di domain izin dan pindah ke `crates/aturan` di Langkah 5. Kedaluwarsa (30 hari, D-19) dihitung dari waktu, bukan disimpan; satu izin aktif per santri dijaga kunci baris santri saat penerbitan dan *exclusion constraint* (rentang terbit–kedaluwarsa yang beririsan, status `aktif`), karena indeks unik parsial akan menahan izin yang sudah kedaluwarsa. Hanya izin aktif yang bisa dibatalkan; pembatalan mengisi `dibatalkan_oleh` dan `dibatalkan_at`. Daftar `/izin` dalam cakupan pengguna, terbaru dulu, 50 per halaman, dengan filter status; query string hanya berisi `status` dan `halaman`. Log `izin_diterbitkan` dan `izin_dibatalkan` berisi ID izin saja. |
| D-74 | Melengkapi NIK santri tanpa NIK (NIK-03, menjawab OP-04): Admin, dan DPD untuk santri yang berdomisili terkini di wilayahnya, membuka "Lengkapi NIK" dari profil santri berstatus `belum_diisi`; santri di luar wilayah 404 dan santri yang sudah ber-NIK kembali ke profil. NIK dicek seperti NIK-01, tetapi bagian tanggal lahir dilewati bila tanggal lahir santri belum diketahui (data lama); NIK yang sudah dipakai ditolak dengan tautan ke pemiliknya (NIK-02). Persetujuan UU PDP wajib dicentang bila santri belum punya dan dicatat atas nama pengguna yang menyimpan. NIK tersimpan dengan status `valid_lokal`, log `nik_dilengkapi`, lalu calon duplikat dicari lagi (D-72). |
| D-75 | Crate aturan bersama (OFF-05): `crates/aturan/` berisi jeda (D-03, usulan OP-02, dihitung per tanggal WIB), urutan dan status kedatangan (D-05, KED-03), urutan pengecekan scan masuk (KED-01; izin berlaku sampai sebelum waktu kedaluwarsanya), saran loker (D-30; seri diputus kode loker terkecil), dan pembeda isi QR (13 digit = kartu santri, `TT-<kode>` = tanda terima; spasi dan akhir baris dari scanner diabaikan). Waktu memakai `jiff` dengan offset WIB tetap +07.00, tanpa basis data zona waktu. Server sudah memakai crate ini untuk peringatan jeda izin dan status kedatangan profil; urutan cek scan masuk dan saran loker dipakai mulai API pos. Profil menghitung status dengan kedatangan di sistem serta menampilkan kedatangan aktif dan riwayatnya di tugas yang membuat tabel kedatangan, karena tabel itu butuh kamar dan perangkat. |
| D-76 | Perangkat pos dan token sinkron (AUTH-05, menjawab OP-17). Admin mendaftarkan perangkat dengan nama di `/perangkat`; server membuat token acak 40 huruf dan angka, menyimpan hanya hash SHA-256-nya (crate `sha2`), dan menampilkan token sekali di halaman rincian lewat flash sesi, tidak pernah di URL atau log. Admin bisa mencabut token (perangkat berhenti sinkron) dan membuat token baru (token lama langsung tidak berlaku, token yang dicabut aktif lagi dengan token baru). Semua rute `/api/pos/` melewati middleware token: token `Bearer` yang tidak dikenal atau dicabut dibalas 401 dengan kode `token_tidak_sah`; permintaan yang sah mengisi `terakhir_sinkron_at`. `GET /api/pos/perangkat` mengembalikan ID dan nama perangkat, untuk memeriksa token saat pos dipasang. Kolom `aktif` belum dipakai. Log `perangkat_didaftarkan`, `token_perangkat_dicabut`, `token_perangkat_dibuat` dengan ID perangkat saja. |
| D-77 | Master kamar, loker, dan jenis barang di web (KMR-01, TTP-05). Ketiganya tidak pernah dihapus karena dipakai riwayat. Admin menambah kamar, mengubah nomor dan putra/putri, serta menonaktifkan dan mengaktifkan kamar di `/kamar`; nomor kamar unik tanpa membedakan huruf besar/kecil. Loker awal PA-001…PA-100 (putra) dan PI-001…PI-100 (putri) diisi migrasi; Admin menambah loker di `/loker` dengan memilih putra atau putri, dan kodenya otomatis nomor berikutnya (misalnya PA-101). Status loker tampil "Kosong" sampai tabel penitipan ada di tugas API pos, lalu menunjukkan jumlah penitipan aktif. Admin menambah dan mengganti nama jenis barang di `/jenis-barang`; nama unik tanpa membedakan huruf besar/kecil. Hanya Admin. Log `kamar_dibuat`, `kamar_diubah`, `kamar_dinonaktifkan`, `kamar_diaktifkan`, `loker_ditambah`, `jenis_barang_dibuat`, `jenis_barang_diubah` dengan ID saja. |
| D-78 | API pos bagian A (OFF-02, OFF-03, TTP-01). Aksi masuk digabung: satu aksi `scan_masuk` membawa kedatangan dan penitipannya, satu aksi `scan_keluar` membawa waktu keluar dan pengambilannya, sehingga server menerima atau menolak keduanya bersama (dibangun di bagian B). Santri boleh datang tanpa menitipkan barang: tanpa penitipan, loker, maupun tanda terima. Jenis barang baru dari pos (aksi `jenis_barang_baru`) dibuat dengan ID perangkat bila namanya baru; bila nama sama sudah ada (tanpa membedakan huruf besar/kecil), ID perangkat disimpan di `jenis_barang_alias` agar aksi lain yang memakainya tetap diterima, dan pos menerima ID final di balasan serta lewat tarik alias. Tarik data: `GET /api/pos/tarik/{tabel}?cursor=` untuk santri, izin, kamar, loker, jenis barang, alias, kedatangan, dan penitipan, urut `(updated_at, id)`, 1000 baris per halaman, baris yang berubah kurang dari 5 detik lalu ditahan; santri hanya kolom ringkas dan tanda `dihapus`. `GET /api/pos/santri/{id}` menarik satu santri beserta izin, kedatangan, dan penitipan aktifnya; `GET /api/pos/santri/{id}/foto` hanya untuk santri dengan izin aktif atau kedatangan aktif. Kirim: `POST /api/pos/aksi` berisi paling banyak 50 aksi berurutan, masing-masing dalam transaksinya sendiri; ID yang sudah ada dibalas hasil tersimpan; aksi yang ditolak tetap disimpan. Penolakan umum `pengguna_tidak_berwenang` (bukan Admin aktif), `jenis_aksi_tidak_dikenal`, `isi_tidak_sah`; kiriman yang tidak bisa dibaca dibalas 422 `kiriman_tidak_sah` tanpa menyimpan apa pun. Log aksi pos memakai waktu di perangkat dan ID perangkat; aksi baru `jenis_barang_digabung`. |

## Open points

Belum diputuskan. Bangun usulannya dan buat mudah diubah.

| ID | Pertanyaan | Usulan |
| --- | --- | --- |
| OP-01 | Scan keluar sebelum 1 minggu (durasi minimal)? | Diizinkan dengan peringatan dan alasan wajib, tercatat di log. |
| OP-02 | Definisi "1 bulan" jeda? | Tanggal yang sama bulan berikutnya; jika tidak ada, akhir bulan itu (keluar 31 Jan → boleh 28/29 Feb). |
| OP-03 | Hak DPD atas data santri? | DPD boleh menambah, mengedit, dan mencatat pindah domisili santri wilayahnya; menghapus hanya Admin. |
| OP-05 | Foto wajib? | Wajib untuk santri baru; santri lama wajib sebelum kartu dicetak. |
| OP-06 | Siapa mencetak kartu? | Admin pusat, dari web, saat santri datang. |
| OP-07 | Hosting? | VPS di Indonesia dengan backup harian; penyedia belum dipilih. |
| OP-08 | Keamanan login? | Password min. 10 karakter, kunci 15 menit setelah 5 gagal, sesi web 12 jam; reset password oleh Admin. |
| OP-09 | Batas wajar jumlah kedatangan lama? | Ditandai jika melebihi 10 × jumlah tahun sejak tanggal masuk pertama, tahun berjalan ikut dihitung (masuk Maret 2024, hari ini Desember 2026 → 3 tahun, batas 30); tanpa tanggal masuk pertama tidak ada batas. Saat Admin mengisi manual hanya diperingatkan (D-63). |
| OP-11 | Pendaftaran santri di aplikasi pos? | Tidak; pendaftaran hanya di web karena nomor santri dibuat server. Santri baru didaftarkan DPD sebelum datang. |
| OP-12 | Cara cetak tanda terima? | Langsung dari Rust ke printer thermal (perintah ESC/POS) tanpa dialog; dialog cetak sebagai cadangan. |
| OP-13 | Login aplikasi pos saat offline? | Bisa bagi akun Admin yang pernah login online di perangkat itu dalam 7 hari terakhir, diverifikasi dengan hash yang disimpan lokal. |
| OP-14 | Sistem operasi perangkat pusat? | Windows 10/11 64-bit. |
| OP-15 | Pemasangan dan pembaruan aplikasi pos? | Installer pertama dipasang manual; pembaruan berikutnya lewat fitur update otomatis Tauri dari server sendiri. |
| OP-16 | Perlindungan data santri di perangkat pos? | Enkripsi disk sistem operasi (BitLocker) wajib aktif, plus login aplikasi; database lokal tidak dienkripsi terpisah. |

### Bahan yang ditunggu

Tidak menghalangi pengembangan; dicatat sebagai dependensi di `05-roadmap.md`: desain final kartu
(ukuran dan tata letak), spesifikasi scanner dan printer struk, daftar kamar, data santri 2017–2026
jika ada, dan PKS Dukcapil.
