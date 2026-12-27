//! Pesan Indonesia untuk penolakan scan masuk (KED-01, UI-03), dibuat di tepi seperti rust.md
//! minta. Aksi lanjutan (koreksi di web) disebut di pesannya.

use aturan::scan_masuk::PenolakanScanMasuk;

use super::domain::PenolakanMasuk;
use super::use_cases::GagalKedatangan;
use crate::aplikasi::PesanGalat;

impl From<GagalKedatangan> for PesanGalat {
    fn from(galat: GagalKedatangan) -> Self {
        match galat {
            GagalKedatangan::Ditolak(penolakan) => Self {
                kode: penolakan.kode(),
                pesan: pesan_penolakan(penolakan),
            },
            GagalKedatangan::Penyimpanan(galat) => galat.into(),
        }
    }
}

fn pesan_penolakan(penolakan: PenolakanMasuk) -> String {
    let pesan = match penolakan {
        PenolakanMasuk::Aturan(aturan) => return pesan_aturan(aturan),
        PenolakanMasuk::BelumLogin => "Login dulu sebelum mencatat scan.",
        PenolakanMasuk::DataBelumTersinkron => {
            "Data santri belum tersinkron. Sambungkan internet lalu sinkronkan."
        }
        PenolakanMasuk::KamarTidakSesuai => "Kamar tidak sesuai jenis kelamin santri.",
        PenolakanMasuk::LokerTidakSesuai => "Loker tidak sesuai jenis kelamin santri.",
        PenolakanMasuk::JenisBarangTidakDitemukan => "Jenis barang tidak ditemukan.",
        PenolakanMasuk::BarangKosong => "Tambahkan minimal satu barang, atau pilih tanpa titipan.",
        PenolakanMasuk::JumlahTidakSah => "Jumlah barang minimal 1.",
        PenolakanMasuk::KeteranganTerlaluPanjang => {
            "Keterangan barang paling panjang 500 karakter."
        }
        PenolakanMasuk::NamaJenisBarangKosong => "Nama jenis barang wajib diisi.",
    };
    pesan.to_owned()
}

fn pesan_aturan(penolakan: PenolakanScanMasuk) -> String {
    match penolakan {
        PenolakanScanMasuk::MasihDiPondok => {
            "Santri masih di pondok. Bila keliru, koreksi kedatangan aktifnya di web.".to_owned()
        }
        PenolakanScanMasuk::TanpaIzin => "Santri belum punya izin aktif dari DPD.".to_owned(),
        PenolakanScanMasuk::JedaBelumTerpenuhi { boleh_masuk } => format!(
            "Jeda belum terpenuhi. Boleh masuk mulai {}. Bila keliru, koreksi kedatangan \
             sebelumnya di web.",
            boleh_masuk.strftime("%d-%m-%Y")
        ),
        PenolakanScanMasuk::NikBelumValid => {
            "NIK santri belum valid. Lengkapi NIK di web.".to_owned()
        }
    }
}
