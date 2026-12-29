# Panduan singkat aplikasi web Baitul Mustaqin

Untuk Admin pusat dan pengurus DPD. Panduan ini membahas aplikasi web saja; aplikasi pos (scan di
pos pusat) ada di `panduan-pos.md`.

## 1. Masuk dan keluar

1. Buka alamat aplikasi, isi **Username** dan **Password**, lalu tekan **Masuk**.
2. Setelah 5 kali salah password, akun terkunci 15 menit. Sesi berakhir sendiri setelah 12 jam.
3. Lupa password: minta Admin pusat meresetnya. Password minimal 10 karakter.
4. Tekan **Keluar** setiap selesai, terutama di komputer bersama.

**Admin dan DPD.** Admin melihat semua santri dan semua menu. DPD hanya melihat santri yang
domisilinya sekarang berada di kab/kota DPD itu; santri lain tidak akan ditemukan.

## 2. Beranda

Beranda menampilkan ringkasan wilayah Anda: jumlah santri (putra/putri), santri baru bulan ini,
data yang belum lengkap, santri yang sedang di pondok, dan izin aktif.

Admin juga melihat **peringatan 6 minggu**: santri yang besok, hari ini, atau sudah lewat 6 minggu
di pondok. Tekan namanya untuk membuka profil.

## 3. Santri

### Mencari santri

Pilih **Cari santri**. Ketik nomor santri atau NIK. Bila mencari dengan nama, isi juga **Tanggal
lahir**. Huruf besar dan kecil tidak dibedakan.

**Daftar santri** memuat semua santri di wilayah Anda. Saringan "belum diisi" dan "belum lengkap"
membantu menemukan data yang perlu dilengkapi (tanpa foto, tanpa NIK, atau kedatangan sebelumnya
belum diisi).

### Mendaftarkan santri baru

1. Pilih **Daftarkan santri**.
2. Isi nama, jenis kelamin, tempat dan tanggal lahir, NIK, alamat (provinsi → kab/kota →
   kecamatan → desa, lalu alamat detail, RT, RW), dan no. HP. Email dan pekerjaan boleh kosong.
3. Isi **Jumlah kedatangan sebelumnya** bila diketahui. Kosong berarti "belum diisi".
4. Tambahkan foto: **Pilih file** (JPG/PNG) atau **Ambil dari kamera**. Atur potongan foto, lalu
   **Pakai foto**.
5. Centang persetujuan pengolahan data pribadi. Tanpa centang ini santri tidak bisa disimpan.
6. Tekan **Daftarkan**. Nomor santri dibuat otomatis dan tidak berubah lagi.

Bila NIK ditolak, pesan menyebut bagian yang tidak cocok (kode kecamatan, tanggal lahir, atau
jenis kelamin). Untuk santri putri, tanggal lahir di NIK ditambah 40. Bila NIK sudah dipakai
santri lain, Anda akan diarahkan ke santri itu bila ia berada di wilayah Anda.

### Profil santri

Profil berisi data diri, foto, status kedatangan, kedatangan aktif, riwayat kedatangan, riwayat
domisili, dan izin. Dari profil Anda bisa:

- **Pindah domisili**: santri pindah alamat. Isi tanggal pindah; alamat lama tetap tersimpan
  sebagai riwayat. Bila pindah ke kab/kota lain, santri tidak lagi terlihat oleh DPD lama.
- **Koreksi alamat**: memperbaiki salah ketik di alamat sekarang, tanpa membuat riwayat baru.
- **Lengkapi NIK**: untuk santri data lama yang belum punya NIK valid.
- **Koreksi kedatangan sebelumnya** (Admin): mengisi atau membetulkan jumlah kedatangan sebelum
  sistem ini dipakai. Status kedatangan ("Ke-n" atau "Sering") langsung dihitung ulang.

## 4. Izin

Santri hanya bisa masuk pondok dengan izin aktif dari DPD-nya (Admin boleh menerbitkan untuk semua
santri).

1. Buka profil santri, lalu tekan **Terbitkan izin**.
2. Izin ditolak bila santri sedang di pondok, NIK belum valid, atau masih punya izin aktif.
3. Bila jeda satu bulan sejak keluar terakhir belum terpenuhi, Anda melihat peringatan dengan
   tanggal paling awal santri boleh masuk.
4. Izin berlaku sampai dipakai saat scan masuk, atau 30 hari setelah terbit.
5. Izin yang masih aktif bisa dibatalkan dengan **Batalkan izin**.

Menu **Izin** menampilkan semua izin di wilayah Anda. Saringlah menurut status: aktif, dipakai,
kedaluwarsa, atau dibatalkan.

## 5. Laporan Excel

Pilih **Laporan**, lalu tentukan **Periode**:

- **Mingguan**: isi tanggal mana pun di minggu itu; laporan memakai Senin sampai Minggu.
- **Bulanan**: pilih bulan dan tahun.

Laporan yang tersedia:

- **Laporan Daerah** (Admin dan DPD): santri per kab/kota dengan alamat, no. HP, email, dan
  kedatangan terakhir. Admin memilih satu atau beberapa kab/kota lewat **Tambah kab/kota**; DPD
  otomatis kab/kotanya sendiri. Centang **Hanya santri yang masuk dalam periode** bila perlu.
  Tanpa centang, semua santri terdaftar ikut, termasuk yang belum pernah datang.
- **Laporan Pusat** (Admin): rekap santri masuk per kab/kota dan daftar setiap kedatangan dalam
  periode.
- **Laporan Penitipan** (Admin): status semua loker. Centang **Sertakan riwayat penitipan dalam
  periode** untuk menambah riwayat barang yang dititipkan.
- **Riwayat Kamar** (Admin): diunduh dari halaman riwayat kamar (lihat bagian 7).

Setiap unduhan tercatat di log aktivitas. File laporan berisi data pribadi santri: simpan di tempat
yang aman, jangan dikirim ke grup umum, dan hapus bila sudah tidak dipakai.

## 6. Calon duplikat dan aksi pos ditolak

- **Calon duplikat**: santri dengan nama dan tanggal lahir sama, atau NIK sama. Admin menekan
  **Bandingkan**, memilih data yang dipertahankan, lalu **Gabungkan**; atau **Bukan duplikat** bila
  memang dua orang berbeda.
- **Aksi pos ditolak**: catatan dari aplikasi pos yang ditolak server (misalnya santri belum punya
  izin). Buka **Tinjau**, perbaiki datanya bila perlu (misalnya terbitkan ulang izin), tulis catatan,
  lalu **Tandai sudah ditinjau**.

## 7. Menu khusus Admin

- **Kelola akun**: **Tambah akun** Admin atau DPD (akun DPD wajib memilih kab/kotanya),
  menonaktifkan akun, dan **Reset password**.
- **Kamar**: **Tambah kamar** (nomor, putra/putri) dan menonaktifkan kamar yang tidak dipakai.
  **Riwayat** pada tiap kamar menampilkan penghuni pada waktu tertentu atau dalam rentang tanggal
  (paling panjang 31 hari), dan bisa diunduh dengan **Unduh Excel**.
- **Loker** dan **Jenis barang**: melihat status loker putra/putri, serta menambah atau mengganti
  nama jenis barang titipan.
- **Kartu santri**: dari profil santri, buka **Kartu santri** untuk melihat pratinjau, lalu tekan
  **Cetak** dan pilih printer kartu di dialog cetak. Kartu baru bisa dicetak bila santri sudah
  punya foto dan nomor santri; bila belum, alasannya tampil di halaman. Setiap cetak tercatat di
  log.
- **Koreksi kedatangan**: dari riwayat kedatangan di profil, tekan **Koreksi** untuk membetulkan
  waktu masuk atau keluar. Alasan wajib diisi; nilai lama tetap tersimpan.
- **Kejadian penitipan**: catat barang yang hilang, rusak, atau tidak sesuai dengan **Catat
  kejadian**.
- **Impor data lama**: unggah file Excel lama (**Unggah dan baca**), pantau kemajuannya, lalu
  selesaikan **Pencocokan kab/kota** untuk nama kab/kota yang belum dikenali. Santri yang perlu dicek
  dan baris yang gagal dibaca tampil di halaman kemajuan.
- **Perangkat pos**: **Daftarkan perangkat** untuk komputer pos. Token hanya tampil sekali; salin ke
  aplikasi pos saat itu juga. **Cabut token** bila perangkat hilang atau tidak dipakai lagi.
- **Log aktivitas**: siapa melakukan apa dan kapan (waktu WIB), disaring menurut tanggal. Log
  disimpan 6 bulan dan tidak bisa diubah atau dihapus.

## 8. Menjaga data pribadi

- Jangan meminjamkan akun. Satu orang, satu akun.
- Jangan memotret layar atau mengirim data santri lewat pesan pribadi atau grup.
- Santri harus setuju datanya diolah sebelum didaftarkan.
- Laporkan ke Admin pusat bila ada data yang salah, akun yang dicurigai dipakai orang lain, atau
  file laporan yang tersebar.
