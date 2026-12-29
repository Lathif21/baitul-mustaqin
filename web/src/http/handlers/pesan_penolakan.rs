//! Pesan Indonesia untuk alasan penolakan aksi pos (OFF-02, D-83). Kodenya sama dengan yang
//! diterima aplikasi pos (D-78, D-79). Panjang tabel mengikuti `Penolakan::SEMUA`, dan tes
//! memastikan setiap penolakan punya pesannya sendiri.

use crate::features::sinkron::domain::Penolakan;

const PESAN: [(Penolakan, &str); Penolakan::SEMUA.len()] = [
    (
        Penolakan::PenggunaTidakBerwenang,
        "Akun di pos bukan Admin aktif.",
    ),
    (
        Penolakan::JenisAksiTidakDikenal,
        "Jenis aksi tidak dikenal server.",
    ),
    (
        Penolakan::IsiTidakSah,
        "Isi aksi tidak lengkap atau bentuknya salah.",
    ),
    (
        Penolakan::NamaJenisBarangKosong,
        "Nama jenis barang kosong.",
    ),
    (Penolakan::SantriTidakDitemukan, "Santri tidak ditemukan."),
    (Penolakan::MasihDiPondok, "Santri masih tercatat di pondok."),
    (Penolakan::TanpaIzin, "Santri tidak punya izin aktif."),
    (
        Penolakan::JedaBelumTerpenuhi,
        "Jeda sejak scan keluar terakhir belum terpenuhi.",
    ),
    (Penolakan::NikBelumValid, "NIK santri belum valid."),
    (
        Penolakan::IzinTidakSesuai,
        "Izin yang dipakai tidak sesuai dengan izin aktif santri.",
    ),
    (
        Penolakan::KamarTidakSesuai,
        "Kamar tidak ada, tidak aktif, atau tidak sesuai.",
    ),
    (
        Penolakan::LokerTidakSesuai,
        "Loker tidak ada atau sedang dipakai.",
    ),
    (
        Penolakan::JenisBarangTidakDitemukan,
        "Jenis barang titipan tidak ditemukan.",
    ),
    (
        Penolakan::KodeTandaTerimaDipakai,
        "Kode tanda terima sudah dipakai.",
    ),
    (
        Penolakan::KedatanganTidakAktif,
        "Kedatangan tidak aktif atau tidak ditemukan.",
    ),
    (
        Penolakan::WaktuKeluarTidakSah,
        "Waktu keluar sebelum waktu masuk.",
    ),
    (
        Penolakan::AlasanKeluarAwalWajib,
        "Alasan keluar awal belum diisi.",
    ),
    (
        Penolakan::BarangBelumDikembalikan,
        "Barang titipan belum dikembalikan.",
    ),
    (
        Penolakan::PenitipanTidakSesuai,
        "Penitipan tidak sesuai dengan kedatangan.",
    ),
];

pub fn pesan_penolakan(penolakan: Penolakan) -> &'static str {
    let pesan = PESAN.iter().find(|(satu, _)| *satu == penolakan);
    pesan.map_or("Aksi ditolak server.", |(_, pesan)| pesan)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn off_02_setiap_penolakan_punya_pesannya_sendiri() {
        for penolakan in Penolakan::SEMUA {
            let cocok = PESAN.iter().filter(|(satu, _)| *satu == penolakan);
            assert_eq!(cocok.count(), 1, "{penolakan:?}");
        }
    }
}
