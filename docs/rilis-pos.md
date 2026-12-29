# Rilis aplikasi pos

Untuk pengurus yang memegang kunci updater. Installer pertama dipasang manual; versi berikutnya
sampai ke komputer pos lewat pembaruan otomatis dari server sendiri (OP-15, D-98).

## 1. Sekali saja: kunci updater

Kunci ini membuktikan bahwa installer berasal dari pengurus. **Simpan kunci privat dan password-nya
di pengelola password, plus satu cadangan offline.** Bila kunci hilang, komputer pos tidak bisa lagi
menerima pembaruan dan harus dipasang ulang manual dengan kunci baru.

1. Di komputer Windows pengurus, dari folder repositori:

   ```
   npm run tauri -w pos -- signer generate -w %USERPROFILE%\.tauri\pos-baitul-mustaqin.key
   ```

   Isi password yang kuat. Perintah ini membuat kunci privat (`.key`) dan kunci publik (`.key.pub`).

2. Salin **isi** `pos-baitul-mustaqin.key.pub` ke `plugins.updater.pubkey` di
   `pos/src-tauri/tauri.conf.json`, lalu commit. Kunci publik boleh ada di repositori; kunci
   privat tidak pernah.
3. Selama kunci publik kosong, `npm run rilis:pos` menolak jalan dan aplikasi pos menolak setiap
   pembaruan.

## 2. Setiap rilis

1. Naikkan `version` di `pos/src-tauri/tauri.conf.json` (format `MAYOR.MINOR.PATCH`, misalnya
   `0.2.0`). Versi harus lebih tinggi dari rilis sebelumnya.
2. Isi kunci di terminal yang sama (PowerShell), lalu buat rilis:

   ```
   $env:TAURI_SIGNING_PRIVATE_KEY = "$env:USERPROFILE\.tauri\pos-baitul-mustaqin.key"
   $rahasia = Read-Host -AsSecureString "Password kunci"
   $env:TAURI_SIGNING_PRIVATE_KEY_PASSWORD = [Net.NetworkCredential]::new('', $rahasia).Password
   npm run rilis:pos -- "Catatan singkat untuk Admin, misalnya: perbaikan cetak tanda terima"
   ```

   Hasilnya di `dist-rilis/<versi>/`: `pos-setup.exe`, `pos-setup.exe.sig`, dan `catatan.txt`.

3. Salin folder `dist-rilis/<versi>/` ke server **staging** di
   `web/storage/app/private/pos-rilis/<versi>/`.
4. Di komputer pos staging (terpasang ke server staging lewat `https://`), buka aplikasi. Spanduk
   "Pembaruan <versi> tersedia" muncul; tekan **Pasang sekarang**. Periksa bahwa aplikasi terbuka
   lagi dengan versi baru di bagian bawah layar, data dan antrean tetap ada, lalu scan berjalan.
5. Salin folder yang sama ke server **produksi**. Komputer pos memeriksa saat dibuka dan tiap 6 jam.

## 3. Pemasangan pertama di komputer pos

1. Salin `pos-setup.exe` ke komputer pos dan jalankan. Windows SmartScreen bisa memperingatkan karena
   installer belum bersertifikat code signing: pilih **More info** → **Run anyway**.
2. Installer memasang untuk akun Windows yang sedang dipakai (tanpa hak administrator) dan
   memasang WebView2 bila belum ada (butuh internet).
3. Lanjutkan dengan langkah **Pasang perangkat** di `panduan-pos.md`.

## Catatan

- Pembaruan hanya lewat `https://`. Pos yang terpasang ke server `http://localhost` tidak
  diperbarui.
- Server hanya menawarkan folder yang berisi installer dan tanda tangannya; folder yang belum
  lengkap diabaikan. Untuk menarik rilis yang bermasalah, hapus foldernya dari server dan rilis
  versi yang lebih tinggi.
