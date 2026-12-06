# Fixture aturan bersama

Kasus uji untuk aturan yang dijalankan di server dan aplikasi pos lewat satu crate Rust,
`crates/aturan/` (D-49): jeda, urutan dan status kedatangan, urutan pengecekan scan masuk, saran loker, dan pembeda isi QR (OFF-05).

Satu file per aturan, `<aturan>.json`:

```json
{
    "aturan": "jeda",
    "kasus": [
        {
            "nama": "keluar 31 Januari boleh masuk 28 Februari",
            "input": {
                "waktu_keluar_terakhir": "2027-01-31T10:00:00+07:00",
                "waktu_scan": "2027-02-28T08:00:00+07:00"
            },
            "hasil": { "boleh": true }
        }
    ]
}
```

- Input berupa JSON biasa: waktu ISO 8601 dengan offset, kode sebagai string, tanpa ID database.
- Penolakan menyimpan `kode` error domain di `hasil`; `kode` yang sama dipakai di server, aplikasi
  pos, dan kunci pesan Vue.
- Tes crate `aturan` memuat setiap file di folder ini. File yang `aturan`-nya tidak punya adapter
  membuat tes gagal.
- Hanya data sintetis; tidak ada data santri asli.

Ubah aturan lewat skill `aturan-bersama`: fixture selalu diubah lebih dulu.
