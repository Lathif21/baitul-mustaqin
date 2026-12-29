# 05 · Roadmap

**Langkah saat ini: Langkah 3 · Impor data lama.**

Kerjakan langkah secara berurutan; langkah berikutnya dimulai setelah semua tugas langkah sekarang
dicentang dan `npm run verify` lolos. Setiap tugas menyebut requirement yang harus terpenuhi beserta
AC-nya.

## Mencatat keputusan

- **Open point terjawab**: pindahkan dari tabel open points ke decision log di `01-overview.md`
  dengan ID `D-` berikutnya, lalu sesuaikan requirement dan data model yang terdampak.
- **Keputusan berubah**: tambahkan entri `D-` baru, dan ubah entri lama menjadi "Diganti oleh D-xx"
  dengan ringkasan isi lamanya. Entri tidak dihapus.
- **Celah baru ditemukan saat implementasi**: tanyakan di chat, lalu catat jawabannya sebagai `D-`
  baru, atau sebagai `OP-` baru beserta usulan jika belum diputuskan.
- Centang tugas di file ini begitu selesai, dan perbarui baris "Langkah saat ini".

## Langkah 1 · Fondasi

- [x] Monorepo: `web/` (kerangka `laravel/rust` dengan Vue), workspace Cargo, npm workspaces,
      `packages/ui`, `fixtures/aturan/` (struktur di `04-tech-setup.md`).
- [x] Skrip root `npm run verify`, `format`, `test:e2e`, dan linter tiap bahasa dengan batas di
      `CLAUDE.md`; git hooks.
- [x] Hook format/lint di `.claude/settings.json` untuk Vue/TypeScript dan Rust (aturan
      kerja sudah ada di `.claude/rules/`).
- [x] `.gitignore` untuk `.env`, build, dan data santri asli (`*.xls`, `*.xlsx` di luar fixtures).
- [x] PostgreSQL, konvensi migrasi dan model (`03-data-model.md`), pola repository.
- [x] Seeder wilayah Kemendagri dan tabel DPD (WIL-01, WIL-03).
- [x] Pindah server dari Laravel PHP ke Laravel Rust (D-49 s.d. D-52): tugas di atas dibangun ulang
      di Rust, kode PHP dihapus, dokumen dan aturan kerja disesuaikan.
- [x] Login web, sesi, role, kunci akun (AUTH-01, OP-08, D-51, D-53); Admin pertama lewat
      `web akun:buat-admin <username> <nama>`.
- [x] Kelola akun Admin dan DPD (AUTH-02, D-54) di `/akun`.
- [x] Pengecekan akses server dan pembatasan wilayah DPD (AUTH-03, AUTH-04, PRIV-03): mekanisme
      `CakupanWilayah` dan grup rute pusat (D-55). Penerapan ke data santri ada di setiap tugas
      Langkah 2.
- [x] Log aktivitas dan penghapusan 6 bulan (LOG-01 s.d. LOG-04, D-56) di `/log`: login dan
      perubahan akun tercatat; aksi fitur lain dicatat oleh tugasnya masing-masing.
- [x] Layout web berbahasa Indonesia dengan format tanggal dan waktu (UI-02, D-57).
- [x] Hapus fitur contoh bawaan template: tidak ada lagi sejak D-49 (kerangka Laravel Rust dipakai
      tanpa fitur contoh).

## Langkah 2 · Data santri

- [x] Domain nomor santri dan urutan tanpa bentrok (SAN-02, D-58).
- [x] Validasi NIK lokal dan keunikan NIK (NIK-01, NIK-02, NIK-04, D-59): aturan dan use case;
      indeks unik NIK dan adaptor pemilik NIK dibuat bersama tabel santri di SAN-01.
- [x] Form pendaftaran dengan dropdown wilayah berjenjang dan persetujuan (SAN-01, WIL-02, PRIV-02,
      D-60),
      termasuk tes pendaftaran paralel lewat HTTP untuk nomor santri tanpa bentrok (SAN-02, D-58),
      indeks unik `nik` dan adaptor `RepositoriPemilikNik` dengan tesnya (NIK-02, D-59).
- [x] Upload/kamera dan crop foto, endpoint foto berakses (FOTO-01, FOTO-02, PRIV-04, D-60).
- [x] Pencarian santri di web (SAN-03), dibatasi `CakupanWilayah` dengan tes 404 di luar wilayah
      (AUTH-03, D-55, D-61).
- [x] Pindah domisili dan koreksi alamat (SAN-04, D-62); riwayat domisili tampil di ringkasan santri
      sampai profil dibuat (SAN-05).
- [x] Profil santri dan pengisian jumlah kedatangan sebelumnya (SAN-05, SAN-06, D-63), termasuk
      tautan petunjuk NIK-02 ke profil santri pemilik NIK (D-60); kedatangan aktif dan riwayatnya di
      profil diisi di Langkah 5.

## Langkah 3 · Impor data lama

- [x] Worker antrean dan halaman kemajuan impor (IMP-01).
- [x] Parser `.xls` dengan deteksi kolom bergeser (IMP-01).
- [x] Normalisasi tanggal dan jenis kelamin (IMP-02).
- [x] Pencocokan kab/kota otomatis dan antrean manual (IMP-03).
- [x] Nomor santri data lama, jumlah kedatangan, NIK dan identitas lama (IMP-04 s.d. IMP-06).
- [x] Impor ulang tanpa duplikat dan ringkasan batch (IMP-07, PRIV-05).
- [x] Daftar calon duplikat dan penggabungan (SAN-07, D-72).
- [ ] Gladi impor file asli di staging; catat temuan sebagai `D-`/`OP-`.

## Langkah 4 · Izin DPD

- [x] Penerbitan izin dengan pengecekan di pondok, NIK, izin ganda, dan peringatan jeda (IZN-01,
      NIK-03).
- [x] Kedaluwarsa dan pembatalan izin (IZN-02).
- [x] Formulir lengkapi NIK dan persetujuan santri lama (NIK-03, D-74).
- [x] Daftar izin per wilayah (IZN-03, D-73). Dikerjakan lebih awal atas persetujuan, selagi gladi
      impor Langkah 3 menunggu file asli.

## Langkah 5 · Kedatangan dan penitipan di server

- [x] Crate `crates/aturan/` dengan fixture aturan bersama: jeda, urutan dan status kedatangan,
      urutan pengecekan scan masuk, saran loker, pembeda isi QR (OFF-05, KED-01, KED-03, OP-02,
      TTP-01, D-75). Jeda izin dan status kedatangan di server memakai crate ini.
- [x] Master kamar, loker, dan jenis barang di web (KMR-01, TTP-05, D-77). Status loker
      menghitung penitipan aktif sejak tabel penitipan ada (D-78).
- [x] Pendaftaran perangkat dan token sinkron (AUTH-05, D-76).
- [x] API pos: tarik data dengan cursor dan terima aksi perangkat dengan idempotensi, termasuk
      penggabungan jenis barang (OFF-02, OFF-03, TTP-01). Bagian A (D-78): tabel, tarik data,
      kirim aksi, dan aksi `jenis_barang_baru`. Bagian B (D-79): aksi `scan_masuk` dengan penitipan
      dan `scan_keluar` dengan pengambilan.
- [x] Profil santri menghitung status kedatangan dengan kedatangan di sistem serta menampilkan
      kedatangan aktif dan riwayatnya, setelah tabel kedatangan ada (SAN-05, D-63, D-75, D-82).
- [x] Daftar aksi "perlu ditinjau" di web (OFF-02, D-83).
- [x] Koreksi kedatangan (KED-04) dan kejadian penitipan (TTP-04) di web (D-85); retensi aksi
      perangkat 6 bulan (D-84).
- [x] Notifikasi 6 minggu di dashboard (KED-05), dengan kartu "Sedang di pondok" dan "Izin
      aktif" yang ditunda D-68 (D-86).
- [x] Riwayat penghuni kamar (KMR-02, D-87); ekspor Excel di Langkah 7 (LAP-04).
- [x] Tes fitur server (`#[laravel::test]`): setiap jenis aksi perangkat diterima dan ditolak sesuai
      aturan.

## Langkah 6 · Aplikasi pos

- [x] Kerangka Tauri + Vue di `pos/` memakai `packages/ui`; SQLite lokal dengan migrasi (D-90).
- [x] Aplikasi pos memakai crate `crates/aturan/` yang sama dengan server (OFF-05).
- [x] Login di aplikasi pos, termasuk login offline (AUTH-06, OP-13, D-93).
- [x] Sinkronisasi, indikator status, dan daftar "perlu ditinjau" (OFF-01 s.d. OFF-04, PRIV-06,
      D-93).
- [x] Halaman scan dengan pembeda isi QR dan notifikasi penolakan (UI-01, UI-03, D-91); kode
      penolakan scan masuk memakai notifikasi yang sama di tugas scan masuk.
- [x] Pencarian santri offline (SAN-03, D-91).
- [x] Scan masuk dengan pemilihan kamar dan penitipan (KED-01, TTP-01, D-94).
- [x] Cetak tanda terima (TTP-02, D-96).
- [x] Scan keluar dengan pengambilan barang (KED-02, TTP-03, OP-01, D-95).
- [x] Tes end-to-end aplikasi pos: alur masuk → titip → keluar → ambil dan setiap jenis penolakan,
      online dan offline lalu sinkron (D-97; penolakan yang tidak bisa dicapai dari layar diuji
      di Rust).

## Langkah 7 · Kartu dan laporan

- [x] Template dan cetak kartu santri (KRT-01, KRT-02, OP-05, OP-06, D-89); uji printer kartu PVC
      nyata di Langkah 8.
- [x] Laporan Pusat, Daerah, Penitipan, Riwayat Kamar (LAP-01 s.d. LAP-04, D-88), termasuk ekspor
      Excel riwayat penghuni kamar (KMR-02, D-87).

## Langkah 8 · Siap pakai

- [x] Installer dan pembaruan otomatis aplikasi pos (D-98); uji manual menunggu kunci tanda
      tangan dari pemilik proyek (`docs/rilis-pos.md`).
- [x] Tinjauan privasi UU PDP terhadap web dan aplikasi pos (PRIV-01 s.d. PRIV-06, D-99):
      ubah data santri (D-100), hapus data pribadi atas permintaan (D-101), peringatan
      BitLocker di pos (D-99).
- [ ] Laporan menghitung santri yang data pribadinya dihapus tanpa identitas (D-102).
- [ ] Impor ulang tidak membuat kembali santri yang data pribadinya dihapus (D-103).
- [ ] Uji perangkat nyata: scanner, printer kartu, printer struk (dibagikan sebagai `STRUK`,
      D-96), komputer pos.
- [ ] Impor data lama ke produksi dan penyelesaian antrean pencocokan.
- [x] Panduan singkat untuk Admin dan DPD: web di `docs/panduan-web.md`, aplikasi pos di
      `docs/panduan-pos.md`.

## Setelah rilis

- Verifikasi NIK ke Dukcapil setelah PKS (D-22, NIK-04).

## Dependensi dari pondok

| Bahan | Dibutuhkan paling lambat |
| --- | --- |
| Daftar kamar | Langkah 5 |
| Spesifikasi scanner dan printer struk | Langkah 6 |
| Sistem operasi komputer pos (D-98) | Langkah 6 |
| Desain final kartu (putra dan putri) | Langkah 7 |
| Data santri 2017–2026, jika ada | Langkah 8 |
| PKS Dukcapil | Setelah rilis |
