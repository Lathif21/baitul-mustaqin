//! Alasan penolakan aksi perangkat; `kode` sama di server, pos, dan pesan tampilan (D-78, D-79).

use aturan::scan_masuk::PenolakanScanMasuk;

use crate::bersama::{GalatPenyimpanan, KodeKesalahan};
use crate::features::kedatangan::domain::{GagalScanKeluar, GagalScanMasuk};

/// Membentuk `Penolakan`, `Penolakan::SEMUA`, dan kodenya dari satu daftar, seperti `Aksi` log.
macro_rules! daftar_penolakan {
    ($($varian:ident => $kode:literal,)+) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Penolakan {
            $($varian,)+
        }

        impl Penolakan {
            pub const SEMUA: [Self; [$($kode),+].len()] = [$(Self::$varian),+];
        }

        impl KodeKesalahan for Penolakan {
            fn kode(&self) -> &'static str {
                match self {
                    $(Self::$varian => $kode,)+
                }
            }
        }
    };
}

daftar_penolakan! {
    PenggunaTidakBerwenang => "pengguna_tidak_berwenang",
    JenisAksiTidakDikenal => "jenis_aksi_tidak_dikenal",
    IsiTidakSah => "isi_tidak_sah",
    NamaJenisBarangKosong => "nama_jenis_barang_kosong",
    SantriTidakDitemukan => "santri_tidak_ditemukan",
    MasihDiPondok => "masih_di_pondok",
    TanpaIzin => "tanpa_izin",
    JedaBelumTerpenuhi => "jeda_belum_terpenuhi",
    NikBelumValid => "nik_belum_valid",
    IzinTidakSesuai => "izin_tidak_sesuai",
    KamarTidakSesuai => "kamar_tidak_sesuai",
    LokerTidakSesuai => "loker_tidak_sesuai",
    JenisBarangTidakDitemukan => "jenis_barang_tidak_ditemukan",
    KodeTandaTerimaDipakai => "kode_tanda_terima_dipakai",
    KedatanganTidakAktif => "kedatangan_tidak_aktif",
    WaktuKeluarTidakSah => "waktu_keluar_tidak_sah",
    AlasanKeluarAwalWajib => "alasan_keluar_awal_wajib",
    BarangBelumDikembalikan => "barang_belum_dikembalikan",
    PenitipanTidakSesuai => "penitipan_tidak_sesuai",
}

impl Penolakan {
    pub fn dari_kode(kode: &str) -> Option<Self> {
        Self::SEMUA.into_iter().find(|satu| satu.kode() == kode)
    }

    /// Penolakan scan masuk; galat penyimpanan tetap galat, bukan penolakan.
    pub fn dari_scan_masuk(gagal: GagalScanMasuk) -> Result<Self, GalatPenyimpanan> {
        Ok(match gagal {
            GagalScanMasuk::SantriTidakDitemukan => Self::SantriTidakDitemukan,
            GagalScanMasuk::Aturan(aturan) => Self::dari_aturan_masuk(aturan),
            GagalScanMasuk::IzinTidakSesuai => Self::IzinTidakSesuai,
            GagalScanMasuk::KamarTidakSesuai => Self::KamarTidakSesuai,
            GagalScanMasuk::LokerTidakSesuai => Self::LokerTidakSesuai,
            GagalScanMasuk::JenisBarangTidakDitemukan => Self::JenisBarangTidakDitemukan,
            GagalScanMasuk::KodeTandaTerimaDipakai => Self::KodeTandaTerimaDipakai,
            GagalScanMasuk::Penyimpanan(galat) => return Err(galat),
        })
    }

    fn dari_aturan_masuk(penolakan: PenolakanScanMasuk) -> Self {
        match penolakan {
            PenolakanScanMasuk::MasihDiPondok => Self::MasihDiPondok,
            PenolakanScanMasuk::TanpaIzin => Self::TanpaIzin,
            PenolakanScanMasuk::JedaBelumTerpenuhi { .. } => Self::JedaBelumTerpenuhi,
            PenolakanScanMasuk::NikBelumValid => Self::NikBelumValid,
        }
    }

    pub fn dari_scan_keluar(gagal: GagalScanKeluar) -> Result<Self, GalatPenyimpanan> {
        Ok(match gagal {
            GagalScanKeluar::KedatanganTidakAktif => Self::KedatanganTidakAktif,
            GagalScanKeluar::WaktuKeluarTidakSah => Self::WaktuKeluarTidakSah,
            GagalScanKeluar::AlasanKeluarAwalWajib => Self::AlasanKeluarAwalWajib,
            GagalScanKeluar::BarangBelumDikembalikan => Self::BarangBelumDikembalikan,
            GagalScanKeluar::PenitipanTidakSesuai => Self::PenitipanTidakSesuai,
            GagalScanKeluar::Penyimpanan(galat) => return Err(galat),
        })
    }
}
