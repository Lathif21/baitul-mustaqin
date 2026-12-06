# Data wilayah

`wilayah-kepmendagri-2025.csv` berisi kode dan nama wilayah administrasi pemerintahan (provinsi,
kab/kota, kecamatan, desa/kelurahan) untuk seeder `wilayah` (WIL-01, D-11, D-47).

## Sumber

- Kepmendagri No. 300.2.2-2430 Tahun 2025 tentang Pemberian dan Pemutakhiran Kode, Data Wilayah
  Administrasi Pemerintahan, dan Pulau.
- Kemendagri hanya menerbitkan keputusan itu sebagai PDF. Berkas ini dikonversi dari
  `db/wilayah.sql` di https://github.com/cahyadsn/wilayah, commit
  `c2eff0881e3c75b8822f8c84ea9d23affc11aadb` (perubahan terakhir berkas: 13 Februari 2026).
- README repositori sumber menyebut `wilayah.sql` mengikuti Kepmendagri 300.2.2-2430; kepala
  berkasnya masih menyebut 300.2.2-2138. Jumlah per tingkat cocok dengan total keputusan: 38
  provinsi, 514 kab/kota, 7.285 kecamatan, 83.762 desa/kelurahan. Tes `WIL-01` memeriksa jumlah ini.

## Format

CSV UTF-8 `kode,nama`, kode tanpa titik (`35`, `3517`, `351701`, `3517012001`), diurutkan dari
tingkat atas ke bawah agar induk selalu dimuat lebih dulu.

## Memperbarui

1. Unduh `db/wilayah.sql` dari commit sumber yang baru, di folder terpisah.
2. `node tooling/scripts/konversi-wilayah.mjs <wilayah.sql> web/database/data/wilayah-kepmendagri-2025.csv`
3. Perbarui commit dan nomor Kepmendagri di README ini. CSV ikut di dalam binary
   (`include_str!`), jadi build ulang, lalu jalankan `web db:seed wilayah --force` (lokal:
   `cargo run -p web -- db:seed wilayah` dari `web/`). Kode yang hilang dari edisi baru
   tidak dihapus, karena mungkin sudah dipakai domisili santri (WIL-01).

## Lisensi sumber

Data berasal dari dokumen pemerintah. Konversi oleh cahya dsn dirilis dengan lisensi MIT:

> Copyright (c) 2025 by cahya dsn. Permission is hereby granted, free of charge, to any person
> obtaining a copy of this software and associated documentation files, to deal in the software
> without restriction, subject to the condition that the above copyright notice and this
> permission notice are included. THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND.
