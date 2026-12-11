use crate::bersama::{GalatPenyimpanan, KodeKesalahan, Tanggal};
use crate::features::akun::domain::CakupanWilayah;
use crate::features::dpd::domain::RepositoriDpd;
use crate::features::log::domain::{Aksi, Entitas, EntriLog, KonteksAksi, PencatatAktivitas};
use crate::features::nik::domain::{Nik, RepositoriPemilikNik, StatusNik};
use crate::features::nik::use_cases::ValidasiNik;
use crate::features::santri::domain::{
    BidangSantri, DataSantriBaru, DomisiliBaru, GagalSimpanSantri, GagalSusunNomor, GalatBidang,
    IsianSah, NomorSantri, PenyimpanFoto, Persetujuan, RepositoriSantri, RepositoriUrutanNomor,
    SantriBaru,
};
use crate::features::santri::use_cases::{BuatNomorSantri, GagalBuatNomor};
use crate::features::wilayah::domain::{KodeWilayah, RepositoriWilayah};

#[path = "periksa_pendaftaran.rs"]
mod periksa;

#[derive(Debug, thiserror::Error)]
pub enum GagalDaftarkanSantri {
    /// Semua isian yang salah sekaligus, agar formulir menandai semuanya dalam satu kali kirim.
    /// `pemilik_nik`: santri yang sudah memakai NIK itu, hanya bila pengguna berhak melihatnya
    /// (NIK-02), agar formulir bisa menaut ke profilnya.
    #[error("isian santri tidak sah: {galat:?}")]
    Isian {
        galat: Vec<GalatBidang>,
        pemilik_nik: Option<String>,
    },
    #[error(transparent)]
    Nomor(GagalSusunNomor),
    /// Persetujuan wajib dicatat atas nama pengguna yang login (PRIV-02).
    #[error("pencatat persetujuan tidak dikenal")]
    TanpaPencatat,
    #[error(transparent)]
    Penyimpanan(#[from] GalatPenyimpanan),
}

impl KodeKesalahan for GagalDaftarkanSantri {
    fn kode(&self) -> &'static str {
        match self {
            Self::Isian { .. } => "isian_santri_tidak_sah",
            Self::Nomor(galat) => galat.kode(),
            Self::TanpaPencatat => "pencatat_tidak_dikenal",
            Self::Penyimpanan(galat) => galat.kode(),
        }
    }
}

impl From<GagalBuatNomor> for GagalDaftarkanSantri {
    fn from(galat: GagalBuatNomor) -> Self {
        match galat {
            GagalBuatNomor::Susun(galat) => Self::Nomor(galat),
            GagalBuatNomor::Penyimpanan(galat) => Self::Penyimpanan(galat),
        }
    }
}

impl From<GagalSimpanSantri> for GagalDaftarkanSantri {
    fn from(galat: GagalSimpanSantri) -> Self {
        match galat {
            GagalSimpanSantri::NikSudahDipakai => Self::Isian {
                galat: vec![GalatBidang::kode(BidangSantri::Nik, "nik_sudah_dipakai")],
                pemilik_nik: None,
            },
            GagalSimpanSantri::Penyimpanan(galat) => Self::Penyimpanan(galat),
        }
    }
}

/// Siapa yang mendaftarkan: konteks untuk log dan persetujuan, cakupan untuk domisili dan NIK.
pub struct Pendaftar<'a> {
    pub konteks: &'a KonteksAksi,
    pub cakupan: &'a CakupanWilayah,
}

#[derive(Debug)]
pub struct HasilPendaftaran {
    pub id: String,
    pub nomor: NomorSantri,
}

/// Adaptor yang dipakai pendaftaran, dikelompokkan agar konstruktor tetap satu parameter.
pub struct PortPendaftaran<W, P, R, D, S, F, L> {
    pub wilayah: W,
    pub validasi_nik: ValidasiNik<W, P>,
    pub nomor: BuatNomorSantri<R>,
    pub dpd: D,
    pub santri: S,
    pub foto: F,
    pub log: L,
}

/// Mendaftarkan santri baru (SAN-01) dengan NIK tervalidasi (NIK-01/02/04), nomor santri
/// (SAN-02), persetujuan (PRIV-02), foto 3:4 (FOTO-02), dan entri log (LOG-01). Dijalankan
/// di dalam satu transaksi database; file foto dihapus lagi bila penyimpanan gagal.
pub struct DaftarkanSantri<W, P, R, D, S, F, L> {
    port: PortPendaftaran<W, P, R, D, S, F, L>,
}

/// Hasil pemeriksaan isian: semua yang dibutuhkan untuk menyimpan, selain nomor dan foto.
struct Terperiksa {
    isian: IsianSah,
    nik: Nik,
    kode_kabkota: KodeWilayah,
    hari_ini: Tanggal,
    persetujuan: Persetujuan,
}

impl<W, P, R, D, S, F, L> DaftarkanSantri<W, P, R, D, S, F, L>
where
    W: RepositoriWilayah,
    P: RepositoriPemilikNik,
    R: RepositoriUrutanNomor,
    D: RepositoriDpd,
    S: RepositoriSantri,
    F: PenyimpanFoto,
    L: PencatatAktivitas,
{
    pub fn new(port: PortPendaftaran<W, P, R, D, S, F, L>) -> Self {
        Self { port }
    }

    pub async fn jalankan(
        &self,
        data: &DataSantriBaru,
        pendaftar: &Pendaftar<'_>,
    ) -> Result<HasilPendaftaran, GagalDaftarkanSantri> {
        let terperiksa = self.periksa(data, pendaftar).await?;
        let foto_path = self.port.foto.simpan(&data.foto).await?;
        let siap = Siap {
            terperiksa,
            foto_path: foto_path.clone(),
            konteks: pendaftar.konteks,
        };
        let hasil = self.simpan(data, siap).await;
        if hasil.is_err() {
            // Galat simpan yang dilaporkan; galat hapus tidak boleh menutupinya.
            self.port.foto.hapus(&foto_path).await.ok();
        }
        hasil
    }

    async fn simpan(
        &self,
        data: &DataSantriBaru,
        siap: Siap<'_>,
    ) -> Result<HasilPendaftaran, GagalDaftarkanSantri> {
        let tanda = self.tandai(&siap.terperiksa, siap.foto_path).await?;
        let nomor = tanda.nomor.clone();
        let santri = siap.terperiksa.menjadi_santri(data, tanda);
        let id = self.port.santri.simpan(&santri).await?;
        let entitas = Some(Entitas::santri(&id));
        let entri = EntriLog::baru(siap.konteks, Aksi::SantriDibuat, entitas);
        self.port.log.catat(&entri).await?;
        Ok(HasilPendaftaran { id, nomor })
    }

    /// Nomor santri dan DPD pendaftar menurut kab/kota domisili (D-60).
    async fn tandai(
        &self,
        terperiksa: &Terperiksa,
        foto_path: String,
    ) -> Result<TandaSantri, GagalDaftarkanSantri> {
        let kabkota = &terperiksa.kode_kabkota;
        let hari_ini = &terperiksa.hari_ini;
        let nomor = self.port.nomor.jalankan(hari_ini, kabkota).await?;
        let dpd = self.port.dpd.temukan_untuk(kabkota).await?;
        Ok(TandaSantri {
            nomor,
            dpd_pendaftar_id: dpd.map(|dpd| dpd.id),
            foto_path,
        })
    }
}

/// Isian yang lolos pemeriksaan beserta foto yang sudah tersimpan.
struct Siap<'a> {
    terperiksa: Terperiksa,
    foto_path: String,
    konteks: &'a KonteksAksi,
}

/// Yang diberikan setelah pemeriksaan lolos: nomor, DPD pendaftar, dan foto tersimpan.
struct TandaSantri {
    nomor: NomorSantri,
    dpd_pendaftar_id: Option<String>,
    foto_path: String,
}

impl Terperiksa {
    fn menjadi_santri(self, data: &DataSantriBaru, tanda: TandaSantri) -> SantriBaru {
        SantriBaru {
            nomor: tanda.nomor,
            data: self.isian,
            jenis_kelamin: data.jenis_kelamin,
            tanggal_lahir: data.tanggal_lahir,
            nik: self.nik,
            status_nik: StatusNik::ValidLokal,
            jumlah_kedatangan_sebelumnya: data.jumlah_kedatangan_sebelumnya,
            dpd_pendaftar_id: tanda.dpd_pendaftar_id,
            foto_path: tanda.foto_path,
            persetujuan: self.persetujuan,
            domisili: DomisiliBaru {
                kode_desa: data.domisili.kode_desa.clone(),
                kode_kabkota: self.kode_kabkota,
                berlaku_sejak: self.hari_ini,
            },
        }
    }
}

#[cfg(test)]
#[path = "daftarkan_santri_tests.rs"]
mod tests;
