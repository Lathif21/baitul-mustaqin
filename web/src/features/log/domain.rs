use std::future::Future;
use std::time::SystemTime;

use crate::bersama::GalatPenyimpanan;

/// Entri log dihapus setelah berumur lebih dari 6 bulan kalender (LOG-03).
pub const UMUR_LOG_BULAN: u32 = 6;

/// Membentuk `Aksi`, `Aksi::SEMUA`, dan `Aksi::kode` dari satu daftar, agar setiap aksi baru
/// cukup satu baris dan pencocokan kodenya tetap lengkap.
macro_rules! daftar_aksi {
    ($($varian:ident => $kode:literal,)+) => {
        /// Aksi yang dicatat (LOG-01). Kodenya stabil: disimpan di database dan menjadi kunci
        /// label di Vue. Aksi fitur lain ditambahkan oleh tugasnya masing-masing.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Aksi {
            $($varian,)+
        }

        impl Aksi {
            pub const SEMUA: [Self; [$($kode),+].len()] = [$(Self::$varian),+];

            pub fn kode(self) -> &'static str {
                match self {
                    $(Self::$varian => $kode,)+
                }
            }
        }
    };
}

daftar_aksi! {
    LoginBerhasil => "login_berhasil",
    LoginGagal => "login_gagal",
    AkunDibuat => "akun_dibuat",
    AkunDinonaktifkan => "akun_dinonaktifkan",
    AkunDiaktifkan => "akun_diaktifkan",
    PasswordDireset => "password_direset",
    SantriDibuat => "santri_dibuat",
    SantriDiubah => "santri_diubah",
    DataSantriDihapus => "data_santri_dihapus",
    DomisiliDipindah => "domisili_dipindah",
    AlamatDikoreksi => "alamat_dikoreksi",
    KedatanganSebelumnyaDiubah => "kedatangan_sebelumnya_diubah",
    ImporDimulai => "impor_dimulai",
    ImporDisimpan => "impor_disimpan",
    SantriDigabung => "santri_digabung",
    CalonDuplikatDitolak => "calon_duplikat_ditolak",
    IzinDiterbitkan => "izin_diterbitkan",
    IzinDibatalkan => "izin_dibatalkan",
    NikDilengkapi => "nik_dilengkapi",
    PerangkatDidaftarkan => "perangkat_didaftarkan",
    TokenPerangkatDicabut => "token_perangkat_dicabut",
    TokenPerangkatDibuat => "token_perangkat_dibuat",
    KamarDibuat => "kamar_dibuat",
    KamarDiubah => "kamar_diubah",
    KamarDinonaktifkan => "kamar_dinonaktifkan",
    KamarDiaktifkan => "kamar_diaktifkan",
    LokerDitambah => "loker_ditambah",
    JenisBarangDibuat => "jenis_barang_dibuat",
    JenisBarangDiubah => "jenis_barang_diubah",
    JenisBarangDigabung => "jenis_barang_digabung",
    ScanMasuk => "scan_masuk",
    BarangDititipkan => "barang_dititipkan",
    ScanKeluar => "scan_keluar",
    BarangDiambil => "barang_diambil",
    AksiPosDitinjau => "aksi_pos_ditinjau",
    KedatanganDikoreksi => "kedatangan_dikoreksi",
    KejadianPenitipanDicatat => "kejadian_penitipan_dicatat",
    KartuDicetak => "kartu_dicetak",
    LaporanDiekspor => "laporan_diekspor",
}

impl Aksi {
    pub fn dari_kode(kode: &str) -> Option<Self> {
        Self::SEMUA.into_iter().find(|aksi| aksi.kode() == kode)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sumber {
    Web,
    Pos,
}

impl Sumber {
    pub fn kode(self) -> &'static str {
        match self {
            Self::Web => "web",
            Self::Pos => "pos",
        }
    }
}

/// Siapa, kapan, dan dari mana sebuah aksi dilakukan. `waktu` adalah waktu kejadian: untuk aksi
/// pos yang offline, waktu di perangkat, bukan waktu sinkron (LOG-02).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KonteksAksi {
    pub waktu: SystemTime,
    pub pengguna_id: Option<String>,
    pub sumber: Sumber,
    pub perangkat_id: Option<String>,
}

impl KonteksAksi {
    pub fn web(waktu: SystemTime, pengguna_id: Option<String>) -> Self {
        Self {
            waktu,
            pengguna_id,
            sumber: Sumber::Web,
            perangkat_id: None,
        }
    }

    /// Aksi perangkat pos: waktu kejadian di perangkat, bukan waktu sinkron (LOG-02).
    pub fn pos(waktu: SystemTime, pengguna_id: &str, perangkat_id: &str) -> Self {
        Self {
            waktu,
            pengguna_id: Some(pengguna_id.to_owned()),
            sumber: Sumber::Pos,
            perangkat_id: Some(perangkat_id.to_owned()),
        }
    }

    /// Login di aplikasi pos sebelum pelakunya diketahui (AUTH-06): sumber pos dan perangkatnya.
    pub fn tamu_pos(waktu: SystemTime, perangkat_id: &str) -> Self {
        Self {
            waktu,
            pengguna_id: None,
            sumber: Sumber::Pos,
            perangkat_id: Some(perangkat_id.to_owned()),
        }
    }

    /// Konteks yang sama atas nama pengguna lain, misalnya akun yang baru saja login.
    pub fn oleh(&self, pengguna_id: String) -> Self {
        Self {
            pengguna_id: Some(pengguna_id),
            ..self.clone()
        }
    }
}

/// Jenis dan ID entitas yang terkena aksi; hanya ID, tanpa data pribadi (PRIV-01).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entitas {
    pub jenis: &'static str,
    pub id: String,
}

impl Entitas {
    pub fn pengguna(id: &str) -> Self {
        Self {
            jenis: "pengguna",
            id: id.to_owned(),
        }
    }

    pub fn santri(id: &str) -> Self {
        Self {
            jenis: "santri",
            id: id.to_owned(),
        }
    }

    pub fn impor_batch(id: &str) -> Self {
        Self {
            jenis: "impor_batch",
            id: id.to_owned(),
        }
    }

    pub fn izin(id: &str) -> Self {
        Self {
            jenis: "izin",
            id: id.to_owned(),
        }
    }

    pub fn calon_duplikat(id: &str) -> Self {
        Self {
            jenis: "calon_duplikat",
            id: id.to_owned(),
        }
    }

    pub fn perangkat(id: &str) -> Self {
        Self {
            jenis: "perangkat",
            id: id.to_owned(),
        }
    }

    pub fn kamar(id: &str) -> Self {
        Self {
            jenis: "kamar",
            id: id.to_owned(),
        }
    }

    pub fn loker(id: &str) -> Self {
        Self {
            jenis: "loker",
            id: id.to_owned(),
        }
    }

    pub fn jenis_barang(id: &str) -> Self {
        Self {
            jenis: "jenis_barang",
            id: id.to_owned(),
        }
    }

    pub fn kedatangan(id: &str) -> Self {
        Self {
            jenis: "kedatangan",
            id: id.to_owned(),
        }
    }

    pub fn penitipan(id: &str) -> Self {
        Self {
            jenis: "penitipan",
            id: id.to_owned(),
        }
    }

    pub fn aksi_perangkat(id: &str) -> Self {
        Self {
            jenis: "aksi_perangkat",
            id: id.to_owned(),
        }
    }
}

/// Satu entri log. `alasan` berisi kode kesalahan atau alasan yang diketik pengguna, tidak
/// pernah nama, NIK, alamat, atau data pribadi lain.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EntriLog {
    pub konteks: KonteksAksi,
    pub aksi: Aksi,
    pub entitas: Option<Entitas>,
    pub alasan: Option<String>,
}

impl EntriLog {
    pub fn baru(konteks: &KonteksAksi, aksi: Aksi, entitas: Option<Entitas>) -> Self {
        Self {
            konteks: konteks.clone(),
            aksi,
            entitas,
            alasan: None,
        }
    }

    pub fn dengan_alasan(self, alasan: &str) -> Self {
        Self {
            alasan: Some(alasan.to_owned()),
            ..self
        }
    }
}

/// Port pencatat. Adaptor database menulis di transaksi yang sedang berjalan, sehingga entri log
/// tersimpan bersama aksinya atau tidak sama sekali.
pub trait PencatatAktivitas {
    fn catat(&self, entri: &EntriLog) -> impl Future<Output = Result<(), GalatPenyimpanan>> + Send;
}

/// Filter halaman log (LOG-04). `pengguna_id` cocok dengan pelaku atau akun yang terkena aksi.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FilterLog {
    pub pengguna_id: Option<String>,
    pub aksi: Option<Aksi>,
    pub mulai: Option<SystemTime>,
    pub sebelum: Option<SystemTime>,
}

/// Baris halaman log, siap ditampilkan.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BarisLog {
    pub waktu: SystemTime,
    pub username_pelaku: Option<String>,
    pub aksi: String,
    pub entitas: Option<String>,
    pub username_entitas: Option<String>,
    pub alasan: Option<String>,
    pub sumber: String,
}

pub const UKURAN_HALAMAN_LOG: u32 = 50;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HalamanLog {
    pub baris: Vec<BarisLog>,
    pub ada_berikutnya: bool,
}

/// Port pembaca dan pembersih log. Tidak ada ubah atau hapus per entri (LOG-03).
pub trait RepositoriLog {
    /// Urut dari yang terbaru; `halaman` mulai dari 1.
    fn daftar(
        &self,
        filter: &FilterLog,
        halaman: u32,
    ) -> impl Future<Output = Result<HalamanLog, GalatPenyimpanan>> + Send;

    /// Menghapus entri yang `waktu`-nya lebih dari [`UMUR_LOG_BULAN`] bulan sebelum `sekarang`.
    fn hapus_yang_kedaluwarsa(
        &self,
        sekarang: SystemTime,
    ) -> impl Future<Output = Result<u64, GalatPenyimpanan>> + Send;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn log_01_kode_aksi_stabil_dan_bisa_dibaca_kembali() {
        for aksi in Aksi::SEMUA {
            assert_eq!(Aksi::dari_kode(aksi.kode()), Some(aksi));
        }
        assert_eq!(Aksi::LoginGagal.kode(), "login_gagal");
        assert_eq!(Aksi::dari_kode("tidak_ada"), None);
    }

    #[test]
    fn log_02_konteks_web_tanpa_perangkat() {
        let konteks = KonteksAksi::web(SystemTime::UNIX_EPOCH, Some("p-1".to_owned()));

        assert_eq!(konteks.sumber.kode(), "web");
        assert_eq!(konteks.perangkat_id, None);
    }
}
