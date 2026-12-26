# 02 · Requirements

Setiap requirement punya ID dan acceptance criteria (AC). Istilah mengikuti `01-overview.md`; angka
`D-xx` dan `OP-xx` merujuk ke decision log dan open points di sana. AC ditulis sebagai kondisi yang
bisa diuji: unit test untuk aturan domain (Rust), tes fitur `#[laravel::test]` untuk endpoint,
Playwright untuk alur web, dan tes end-to-end aplikasi pos untuk alur scan.

Tempat: **[web]** = aplikasi web Laravel Rust, **[pos]** = aplikasi pos, **[server]** = aturan di server
yang berlaku untuk keduanya.

## PRIV · Privasi dan keamanan (berlaku untuk setiap perubahan)

- **PRIV-01** Data pribadi (nama, NIK, alamat, no. HP, email, foto) tidak muncul di URL, log
  aktivitas, log server, maupun log aplikasi pos. Halaman memakai ID internal, bukan nomor santri
  atau NIK, di URL.
- **PRIV-02** Setiap santri punya catatan persetujuan pengolahan data (waktu dan pencatat). Santri
  baru tidak bisa disimpan tanpa persetujuan. Santri lama: lihat D-74.
- **PRIV-03** Setiap aksi baca/tulis dicek izinnya di server menurut role dan wilayah (AUTH-03),
  termasuk aksi perangkat dari aplikasi pos.
- **PRIV-04** Foto hanya bisa diambil oleh pengguna yang sedang login dan berhak atas santri itu,
  atau oleh perangkat terdaftar untuk santri dengan izin aktif atau kedatangan aktif.
- **PRIV-05** Data mentah file impor dihapus setelah batch impor dinyatakan selesai.
- **PRIV-06** Data santri di perangkat pos dilindungi sesuai OP-16; foto yang tidak lagi dibutuhkan
  (tidak ada izin aktif dan kedatangan aktif) dihapus dari perangkat saat sinkronisasi.

## AUTH · Akun dan akses

- **AUTH-01** [web] Login dengan username dan password. AC: password salah menampilkan pesan umum
  yang tidak membedakan username salah dan password salah; aturan kunci akun mengikuti OP-08.
- **AUTH-02** [web] Admin membuat, menonaktifkan, dan mereset password akun Admin dan DPD. AC: akun
  DPD wajib terhubung ke tepat satu DPD; akun nonaktif tidak bisa login di web maupun aplikasi pos.
- **AUTH-03** [server] Pembatasan wilayah DPD. AC: pengguna DPD hanya bisa melihat, mencari, dan
  mengekspor santri yang domisili terkininya di kab/kota DPD-nya; permintaan ke santri lain mendapat
  404.
- **AUTH-04** [server] Fitur pusat (kamar, loker, kartu, impor, log, Laporan Pusat, Laporan
  Penitipan, Riwayat Kamar, koreksi kedatangan, perangkat) hanya untuk Admin.
- **AUTH-05** [web] Admin mendaftarkan perangkat pos dan mendapat token sinkron yang ditampilkan
  sekali. AC: API pos menolak permintaan tanpa token yang aktif; Admin bisa mencabut token, dan
  perangkat dengan token dicabut berhenti sinkron (D-76).
- **AUTH-06** [pos] Login di aplikasi pos hanya untuk akun Admin. AC: login online diverifikasi
  server; login offline mengikuti OP-13; setiap aksi perangkat membawa ID pengguna yang login.

## WIL · Wilayah dan DPD

- **WIL-01** [server] Data wilayah Kemendagri (provinsi s.d. desa/kelurahan) dimuat lewat seeder dan
  bisa diperbarui tanpa mengubah kode wilayah yang sudah dipakai.
- **WIL-02** [web] Input alamat memakai dropdown berjenjang provinsi → kab/kota → kecamatan → desa,
  plus alamat detail, RT, dan RW.
- **WIL-03** [server] Satu DPD per kab/kota. AC: membuat DPD kedua untuk kab/kota yang sama ditolak.

## SAN · Data santri

- **SAN-01** [web] Admin dan DPD mendaftarkan santri dengan field D-14. AC: nama, jenis kelamin,
  tempat & tanggal lahir, NIK, domisili, no. HP, foto (OP-05), dan persetujuan wajib; email opsional.
- **SAN-02** [server] Nomor santri dibuat server saat santri disimpan (format di `01-overview.md`).
  AC: dua pendaftaran di tanggal dan DPD yang sama mendapat `NNN` berurutan tanpa celah dan tanpa
  bentrok, juga saat disimpan bersamaan; nomor tidak berubah saat data diedit atau domisili pindah.
- **SAN-03** [web, pos] Pencarian santri dengan nomor santri, NIK (D-61), atau nama + tanggal
  lahir. AC: pencarian nama tidak peka huruf besar/kecil; hasil dibatasi wilayah untuk DPD; di
  aplikasi pos pencarian bekerja offline dari salinan lokal.
- **SAN-04** [web] Pindah domisili membuat riwayat baru dengan tanggal berlaku; koreksi alamat
  mengubah domisili aktif tanpa riwayat baru (D-62). AC: keduanya tercatat di log; riwayat tampil di
  profil santri (D-63).
- **SAN-05** [web] Profil santri menampilkan status kedatangan, kedatangan aktif (jika ada), riwayat
  kedatangan, riwayat domisili, dan penanda "kedatangan sebelumnya belum diisi" (D-63; kedatangan
  aktif dan riwayatnya terisi mulai Langkah 5).
- **SAN-06** [web] Jumlah kedatangan sebelumnya bisa diisi atau dikoreksi Admin kapan saja. AC:
  status kedatangan langsung dihitung ulang; daftar santri punya filter "belum diisi" (D-63) dan
  "belum lengkap" (D-68).
- **SAN-07** [web] Daftar calon duplikat (nama + tanggal lahir sama, atau NIK sama) untuk diputuskan
  Admin (D-72).

## NIK · NIK

- **NIK-01** [server] Validasi NIK lokal. AC: ditolak bila bukan 15 atau 16 digit (NIK lama 15 digit, D-81); bila 6 digit pertama
  bukan kode kecamatan yang ada; bila digit 7–12 tidak cocok dengan tanggal lahir (tanggal + 40 untuk
  putri); atau bila jenis kelamin tidak cocok. Pesan menyebut bagian yang tidak cocok.
- **NIK-02** [server] NIK unik antar santri. AC: NIK yang sudah dipakai ditolak dengan petunjuk ke
  data santri pemiliknya (hanya jika pengguna berhak melihatnya).
- **NIK-03** [server] Santri lama tanpa NIK valid ditandai "NIK perlu dilengkapi"; izin tidak bisa
  terbit sampai NIK valid (D-21). NIK dilengkapi lewat formulir "Lengkapi NIK" di profil
  santri (D-74).
- **NIK-04** [server] Status NIK disimpan (`belum_diisi`, `valid_lokal`, `terverifikasi_dukcapil`)
  agar verifikasi Dukcapil bisa ditambahkan tanpa mengubah alur (D-22).

## FOTO · Foto

- **FOTO-01** [web] Foto diunggah dari file atau diambil dari kamera perangkat. AC: bekerja di
  desktop dan ponsel; menerima JPG/PNG.
- **FOTO-02** [web] Foto di-crop ke rasio 3:4 sebelum disimpan dan dikompres ke maksimal 800 px
  tinggi.

## IZN · Izin DPD

- **IZN-01** [web] DPD menerbitkan izin untuk santri di wilayahnya; Admin untuk semua santri (D-73).
  AC: ditolak bila santri sedang
  di pondok, bila NIK belum valid, atau bila sudah ada izin aktif; jika jeda belum terpenuhi saat
  penerbitan, DPD melihat peringatan dengan tanggal paling awal boleh masuk.
- **IZN-02** [server] Izin aktif sampai dipakai pada satu scan masuk atau sampai 30 hari setelah
  terbit (D-19). DPD dan Admin bisa membatalkan izin yang masih aktif (D-73).
- **IZN-03** [web] DPD melihat daftar izin wilayahnya dengan status aktif, dipakai, kedaluwarsa,
  dibatalkan.

## KED · Kedatangan

- **KED-01** [pos] Scan masuk dari QR kartu (atau hasil pencarian SAN-03). Urutan pengecekan, dan
  pesan penolakan yang spesifik untuk masing-masing (aturan bersama):
  1. santri tidak sedang di pondok (D-07; aksi: koreksi kedatangan aktif di web),
  2. ada izin aktif (D-18),
  3. jeda terpenuhi (D-03, OP-02; aksi: koreksi kedatangan sebelumnya di web),
  4. NIK valid.
  AC: bila lolos, Admin memilih kamar (sesuai jenis kelamin) lalu masuk ke penitipan (TTP-01);
  kedatangan baru tersimpan hanya setelah penitipan selesai; izin berubah menjadi "dipakai".
- **KED-02** [pos] Scan keluar: scan kartu, lalu pengembalian barang (TTP-03). AC: kedatangan
  ditutup dengan waktu keluar presisi menit; jika durasi < 7 hari berlaku OP-01 (alasan disimpan di
  kedatangan, D-79).
- **KED-03** [server, pos] Urutan dan status kedatangan (aturan bersama). AC: kedatangan sebelumnya
  9 → kedatangan pertama di sistem berstatus "Ke-10", berikutnya "Sering"; "belum diisi" dihitung 0.
- **KED-04** [web] Admin mengedit waktu masuk/keluar kedatangan dengan alasan wajib. AC: nilai lama
  dan baru disimpan permanen sebagai koreksi; waktu keluar tidak boleh sebelum waktu masuk;
  kedatangan tidak boleh tumpang tindih dengan kedatangan lain santri yang sama; koreksi ikut
  tersinkron ke aplikasi pos.
- **KED-05** [web] Dashboard Admin menampilkan santri dengan kedatangan aktif yang mencapai 6 minggu
  besok (H-1) atau hari ini/terlewat (hari H).

## KMR · Kamar

- **KMR-01** [web] Admin mengelola master kamar (nomor, putra/putri, aktif). Kamar nonaktif tidak
  muncul di pilihan scan masuk.
- **KMR-02** [web] Riwayat penghuni: pilih kamar + tanggal & jam:menit → santri yang kedatangannya
  aktif pada waktu itu; atau pilih kamar + rentang → semua penghuni beserta waktu masuk dan keluar.
  AC: hasil bisa diekspor ke Excel (dibangun bersama LAP-04, D-87).

## TTP · Penitipan dan loker

- **TTP-01** [pos] Penitipan saat scan masuk: barang (jenis barang + jumlah + keterangan) dan loker.
  AC: jenis barang baru bisa ditambahkan langsung dari dropdown, juga saat offline, dan digabung
  dengan jenis bernama sama (tanpa membedakan huruf besar/kecil) saat sinkron; sistem menyarankan
  loker kosong sejenis, atau, jika semua terisi, loker sejenis dengan penitipan aktif paling sedikit
  (D-30, aturan bersama).
- **TTP-02** [pos] Tanda terima tercetak di printer struk (OP-12): nomor santri, nama, loker, daftar
  barang, waktu titip, dan QR berisi kode tanda terima (`TT-` + kode unik, berbeda dari isi QR
  kartu). AC: bisa dicetak ulang dari aplikasi pos selama penitipan masih aktif.
- **TTP-03** [pos] Pengambilan barang saat scan keluar: scan QR tanda terima, cocokkan dengan santri,
  tampilkan barang dan loker, konfirmasi dikembalikan. AC: QR tanda terima milik santri lain
  ditolak; tanpa tanda terima, Admin memilih "tanda terima hilang" dan konfirmasi dengan scan QR
  kartu (D-28); scan keluar tidak bisa selesai sebelum konfirmasi (D-29).
- **TTP-04** [web, pos] Admin mencatat kejadian penitipan (hilang, rusak, tidak sesuai) dengan
  keterangan.
- **TTP-05** [web, pos] Status loker: kosong atau terisi (jumlah penitipan aktif). Loker kembali
  kosong saat semua penitipan aktifnya diambil.

## KRT · Kartu santri

- **KRT-01** [web] Cetak kartu satuan dari profil santri sesuai desain (D-23, D-24), lewat dialog
  cetak browser ke printer kartu PVC. AC: QR berisi persis nomor santri; alamat panjang mengecil agar
  muat tanpa terpotong; tombol cetak nonaktif bila foto belum ada (OP-05).
- **KRT-02** [web] Tata letak kartu dibuat dari satu template agar mudah diganti saat desain final
  datang.

## IMP · Impor data lama

- **IMP-01** [web] Admin mengunggah file `.xls`/`.xlsx` tanpa baris judul dengan susunan kolom yang
  bergeser; impor diproses di antrean latar. AC: parser mengenali posisi tanggal masuk, jumlah
  kedatangan, jenis identitas, dan nomor identitas dari pola isinya; baris yang tidak bisa dibaca
  masuk daftar gagal dengan alasannya; halaman menampilkan kemajuan impor.
- **IMP-02** Normalisasi: tanggal dua format (`DDMMYYYY`, `YYYYMMDD`) dengan tahun 1980–tahun ini;
  tanggal lahir hanya tahun disimpan sebagai "perlu dilengkapi"; jenis kelamin dirapikan ke `L`/`P`.
- **IMP-03** Pencocokan kab/kota teks bebas ke kode Kemendagri (sekitar 822 variasi). AC: kecocokan
  pasti diterapkan otomatis; sisanya masuk antrean pencocokan manual yang bisa dikerjakan per nilai
  teks (satu keputusan berlaku untuk semua baris dengan teks yang sama).
- **IMP-04** Nomor santri data lama dibuat dari tanggal masuk + kab/kota hasil pencocokan, urutan per
  tanggal per DPD mengikuti nomor lama lalu nama. Baris tanpa tanggal masuk atau tanpa kab/kota belum
  diberi nomor sampai dilengkapi.
- **IMP-05** Jumlah kedatangan dari kolom data lama; kosong = "belum diisi"; nilai di atas batas
  OP-09 ditandai untuk dicek.
- **IMP-06** NIK lama diambil jika lolos NIK-01; selain itu disimpan sebagai identitas lama (jenis +
  nomor) dan santri ditandai "NIK perlu dilengkapi".
- **IMP-07** Impor bisa dijalankan ulang (D-37). AC: baris yang sama (nomor lama + nama + tanggal
  lahir) tidak membuat santri ganda; hasil setiap batch diringkas (baru, diperbarui, gagal, perlu cek).

## LAP · Laporan Excel

[web] Rentang waktu: 1 minggu atau 1 bulan, kecuali disebut lain. File diunduh langsung dari halaman
`/laporan` (D-88); antrean latar untuk laporan besar masih usulan (OP-20). Setiap ekspor tercatat di
log dengan nama laporan dan filter, tanpa nama.

- **LAP-01** Laporan Pusat (Admin). Sheet "Rekap Wilayah": per kab/kota — provinsi, kab/kota, jumlah
  santri masuk, putra, putri, "Sering", diurutkan terbanyak, dengan baris total. Sheet "Daftar Santri
  Masuk": per kedatangan — nomor santri, nama, jenis kelamin, kab/kota, provinsi, waktu masuk, waktu
  keluar, kamar, status kedatangan. Wilayah = domisili saat kedatangan (D-13).
- **LAP-02** Laporan Daerah (Admin; DPD untuk wilayahnya). Filter: satu atau lebih kab/kota (wajib)
  dan rentang (opsional). Kolom: nomor santri, nama, jenis kelamin, tanggal lahir, alamat lengkap,
  no. HP, email, waktu masuk dan keluar terakhir, status kedatangan. Dengan rentang: santri yang masuk
  dalam rentang; tanpa rentang: semua santri terdaftar, yang belum pernah datang berstatus "Belum ada
  kedatangan".
- **LAP-03** Laporan Penitipan (Admin). Sheet "Status Loker": semua loker, status, nomor santri dan
  nama pemakai. Sheet "Riwayat Penitipan" (dengan rentang): nomor santri, nama, loker, barang, waktu
  titip, waktu ambil, cara ambil, kejadian.
- **LAP-04** Riwayat Kamar diekspor sesuai KMR-02 (D-87).

## LOG · Log aktivitas

- **LOG-01** Dicatat: login (berhasil dan gagal, web dan pos), tambah/edit/hapus santri, pindah
  domisili, koreksi alamat, perubahan NIK, terbit/batal izin, scan masuk, scan keluar, penolakan
  scan, edit kedatangan, penitipan, pengambilan (termasuk tanpa tanda terima), kejadian penitipan,
  cetak kartu, impor, ekspor laporan, perubahan akun, pendaftaran/pencabutan perangkat, sinkronisasi.
- **LOG-02** Setiap entri: waktu kejadian, pengguna, aksi, jenis dan ID entitas, alasan (jika ada),
  sumber (`web`/`pos`), dan perangkat (untuk aksi pos). AC: tanpa data pribadi (PRIV-01); aksi pos
  yang dilakukan offline tercatat dengan waktu kejadian di perangkat, bukan waktu sinkron.
- **LOG-03** Entri lebih dari 6 bulan terhapus otomatis setiap hari. Log tidak bisa diedit atau
  dihapus lewat antarmuka.
- **LOG-04** [web] Admin bisa melihat dan memfilter log per pengguna, aksi, dan tanggal.

## OFF · Aplikasi pos dan sinkronisasi

- **OFF-01** [pos] Aplikasi pos menjalankan scan masuk, scan keluar, penitipan, pengambilan, dan
  cetak tanda terima tanpa internet, memakai database lokal: data ringkas semua santri (tanpa foto),
  foto santri yang punya izin aktif atau kedatangan aktif, izin aktif, kedatangan aktif, penitipan
  aktif, kamar, loker, jenis barang. AC: dengan jaringan diputus, alur masuk → titip → keluar → ambil
  berjalan penuh.
- **OFF-02** [server, pos] Setiap aksi ditulis lokal lalu dikirim berurutan sebagai aksi perangkat
  dengan ID unik. AC: server menjalankan aturan lagi; mengirim aksi yang sama dua kali tidak membuat
  data ganda; aksi yang ditolak server tampil di daftar "perlu ditinjau" di aplikasi pos dan di web,
  dan tidak hilang.
- **OFF-03** [pos] Sinkronisasi otomatis tiap 1 menit saat online, saat koneksi kembali, dan lewat
  tombol manual; saat online, data santri yang di-scan ditarik dulu dari server sebelum pengecekan
  scan masuk. Indikator status (online/offline, jumlah antrean, waktu sinkron terakhir) selalu
  terlihat.
- **OFF-04** [pos] Santri yang tidak ada di salinan lokal (misalnya baru didaftarkan saat perangkat
  offline) ditolak dengan pesan "data belum tersinkron". Pendaftaran, izin, impor, laporan, dan
  kartu hanya ada di web (OP-11).
- **OFF-05** [server, pos] Aturan bersama (jeda, urutan dan status kedatangan, urutan pengecekan scan
  masuk, saran loker, pembeda isi QR) memberi hasil yang sama di server dan aplikasi pos. AC: setiap
  kasus di `fixtures/aturan/` lolos di tes crate `aturan` yang dipakai server dan aplikasi pos.

## UI · Antarmuka

- **UI-01** Web responsif untuk Admin dan DPD. Aplikasi pos bisa dipakai penuh dengan keyboard dan
  scanner (scanner bekerja sebagai input keyboard yang diakhiri Enter).
- **UI-02** Antarmuka berbahasa Indonesia; tanggal `DD-MM-YYYY`, waktu 24 jam `HH:mm`, zona WIB.
- **UI-03** [pos] Penolakan scan tampil sebagai notifikasi yang jelas, dengan suara/warna berbeda
  dari scan berhasil, dan aksi lanjutan bila ada.
- **UI-04** Komponen yang tampil di kedua aplikasi (ringkasan santri, notifikasi scan, daftar barang
  titipan, status loker) dibuat sekali di `packages/ui` dan dipakai web dan aplikasi pos.
