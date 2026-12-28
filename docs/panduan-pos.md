# Panduan singkat aplikasi pos Baitul Mustaqin

Untuk Admin yang bertugas di pos scan pusat. Aplikasi pos mencatat santri masuk dan keluar pondok
beserta barang titipannya, dan tetap bisa dipakai saat internet putus. Panduan aplikasi web ada di
`panduan-web.md`.

## 1. Sebelum dipakai (sekali per komputer)

Dikerjakan oleh Admin pusat atau petugas IT:

1. Komputer pos memakai Windows 10/11 64-bit dengan **BitLocker aktif**, karena data santri
   tersimpan di komputer ini.
2. Pasang printer struk thermal, lalu **bagikan (share) printer itu di Windows dengan nama
   `STRUK`**. Tanpa ini tanda terima tidak tercetak.
3. Pasang scanner QR USB (mode keyboard, mengirim Enter di akhir scan).
4. Di web, buka **Perangkat pos** → **Daftarkan perangkat**, lalu salin tokennya.
5. Buka aplikasi pos. Di layar **Pasang perangkat**, isi **Alamat server** (alamat web, diawali
   `https://`) dan **Token perangkat**, lalu tekan **Pasang**. Penarikan data pertama bisa memakan
   beberapa menit.

## 2. Masuk dan keluar

1. Isi **Username** dan **Password** akun Admin, lalu tekan **Masuk**. Akun DPD tidak bisa masuk di
   pos.
2. Saat internet putus, akun yang pernah masuk online di komputer ini dalam 7 hari terakhir tetap
   bisa masuk ("login offline").
3. Setelah 5 kali salah password, login terkunci 15 menit. Sesi berakhir sendiri setelah 12 jam.
4. Tekan **Keluar** setiap selesai bertugas.

## 3. Status sinkron

Bilah di atas halaman selalu menunjukkan **Online** atau **Offline**, jumlah **Antrean** (catatan
yang belum terkirim ke server), dan waktu **Sinkron terakhir**. Aplikasi menyinkronkan sendiri
setiap menit; tekan **Sinkronkan** untuk langsung mengirim.

Saat **Offline**, scan tetap bisa dilakukan. Catatan masuk antrean dan terkirim otomatis begitu
internet kembali. Jangan menutup aplikasi atau mematikan komputer selama antrean belum 0 bila bisa
dihindari; catatannya tidak hilang, tetapi baru terkirim saat aplikasi dibuka lagi.

## 4. Halaman scan

Pilih mode dengan tombol **Masuk (F1)** atau **Keluar (F2)**, atau tekan F1/F2 di keyboard. Kotak
scan selalu siap menerima scan. Setiap hasil tampil dengan warna, tulisan, dan suara:

- **Berhasil** (hijau, satu nada tinggi): lanjutkan.
- **Ditolak** (merah, dua nada rendah): baca pesannya; tidak ada yang tercatat.

### Scan masuk

1. Mode **Masuk**, scan kartu santri.
2. Bila santri boleh masuk, pilih **Kamar** (hanya kamar putra/putri yang sesuai).
3. Bila santri menitipkan barang, centang **Titip barang**:
   - **Loker** sudah terisi saran loker; ganti bila perlu.
   - Pilih **Jenis barang**, isi **Jumlah** dan **Keterangan** (misalnya warna), dan tekan **Tambah
     barang** untuk baris berikutnya.
   - Jenis yang belum ada bisa ditambah di **Jenis barang baru** → **Tambah jenis**, juga saat
     offline.
4. Tekan **Simpan scan masuk**. Tanda terima langsung tercetak bila ada titipan. Serahkan ke
   santri: tanda terima ini dipakai saat mengambil barang.

Bila tanda terima gagal tercetak, scan tetap tercatat. Periksa printer, lalu tekan **Cetak ulang
tanda terima**.

### Scan keluar

1. Mode **Keluar**, scan kartu santri. Kamar, waktu masuk, dan barang titipan tampil.
2. Bila santri keluar **sebelum seminggu**, isi **Alasan keluar** (wajib).
3. Bila ada barang titipan, scan **tanda terima** santri itu. Bila tanda terimanya hilang, centang
   **Tanda terima hilang** lalu scan **kartu santri** yang sama. Serahkan barang setelah muncul
   "Barang cocok".
4. Tekan **Simpan scan keluar**. Tombol ini baru aktif setelah barang dikonfirmasi kembali.

Untuk mengetik alasan, klik kotak alasan; untuk scan berikutnya, klik lagi kotak scan.

### Pesan penolakan yang sering muncul

- **Santri masih di pondok**: Santri belum di-scan keluar. Bila keliru, koreksi kedatangannya di
  web.
- **Santri belum punya izin aktif dari DPD**: Minta DPD menerbitkan izin, lalu scan lagi.
- **Jeda belum terpenuhi**: Santri baru boleh masuk mulai tanggal yang disebut. Bila keliru, koreksi
  kedatangan sebelumnya di web.
- **NIK santri belum valid**: Lengkapi NIK di web.
- **Data santri belum tersinkron**: Sambungkan internet, tekan **Sinkronkan**, lalu scan lagi.
- **Santri tidak sedang di pondok**: Santri tidak punya kedatangan aktif; tidak perlu scan keluar.
- **Tanda terima atau kartu ini bukan milik santri tersebut**: Periksa tanda terima yang dipegang
  santri.
- **Kembalikan barang titipan dulu**: Scan tanda terima, atau centang **Tanda terima hilang** dan
  scan kartu.
- **QR tidak dikenal**: Yang di-scan bukan kartu santri atau tanda terima pondok.

## 5. Cari santri

Untuk santri yang kartunya tertinggal atau rusak. Pilih **Cari santri**, ketik nomor santri, atau
sebagian nama bersama **Tanggal lahir**. Tekan **Pilih** untuk membuka santri itu di halaman scan,
sama seperti scan kartunya. NIK tidak bisa dicari di pos; cari lewat web.

Santri yang masih menitipkan barang punya tombol **Cetak ulang tanda terima** di hasil pencarian.

## 6. Perlu ditinjau

Kadang server menolak catatan yang sudah diterima pos saat offline, misalnya izin santri dibatalkan
di web sebelum catatan pos terkirim. Catatan itu muncul di **Perlu ditinjau** dengan alasannya.

1. Beri tahu Admin pusat. Tinjau di web pada menu **Aksi pos ditolak** dan perbaiki datanya.
2. Setelah itu tekan **Sudah ditinjau di web** di pos.

## 7. Pembaruan aplikasi

Bila ada versi baru, muncul kotak **Pembaruan <versi> tersedia** di bawah status sinkron. Aplikasi
memeriksanya saat dibuka dan setiap 6 jam, dan tidak pernah memasang sendiri.

1. Tunggu sampai tidak ada santri yang sedang dilayani.
2. Tekan **Pasang sekarang**. Aplikasi menyinkronkan antrean, lalu tertutup dan terbuka lagi dalam
   versi baru (versi tertulis di bagian bawah layar). Data dan antrean tetap ada.
3. Bila muncul pesan bahwa installer tidak sah, jangan coba lagi; beri tahu Admin pusat.

## 8. Menjaga data pribadi

- Jangan meninggalkan pos dalam keadaan masuk; tekan **Keluar** bila pergi.
- Jangan memotret layar atau tanda terima santri lain.
- Tanda terima berisi nama santri: minta santri menyimpannya dan menyerahkannya kembali saat
  mengambil barang.
- Bila komputer pos hilang, segera minta Admin pusat membuka perangkat itu di **Perangkat pos** dan
  menekan **Cabut token**.
