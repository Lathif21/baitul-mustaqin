//! Fake port santri di memori untuk tes unit use case.

use std::collections::HashMap;
use std::sync::Mutex;

use crate::features::wilayah::domain::KodeWilayah;

use crate::bersama::{GalatPenyimpanan, Tanggal};
use crate::features::akun::domain::CakupanWilayah;

use crate::features::nik::domain::StatusNik;

use super::domain::{
    BATAS_HASIL_CARI, BarisDaftar, DataDiriProfil, FilterDaftar, GagalAmbilUrutan,
    GagalSimpanSantri, HalamanDaftar, HasilCari, JenisKelamin, KataKunciSantri, KedatanganProfil,
    PenyimpanFoto, ProfilSantri, RepositoriSantri, RepositoriUrutanNomor, RingkasanSantri,
    SantriBaru, SaringanDaftar, UKURAN_HALAMAN_DAFTAR, URUTAN_TERAKHIR,
};

type Kunci = (Tanggal, String);

#[derive(Default)]
pub struct UrutanNomorMemori {
    terakhir: Mutex<HashMap<Kunci, u16>>,
}

impl UrutanNomorMemori {
    /// Penghitung yang urutan terakhirnya untuk tanggal dan DPD itu sudah terpakai.
    pub fn dengan_terakhir(tanggal: &Tanggal, kode_dpd: &KodeWilayah, terakhir: u16) -> Self {
        let kunci = (*tanggal, kode_dpd.nilai().to_owned());
        Self {
            terakhir: Mutex::new(HashMap::from([(kunci, terakhir)])),
        }
    }
}

impl RepositoriUrutanNomor for &UrutanNomorMemori {
    async fn ambil_berikutnya(
        &self,
        tanggal: &Tanggal,
        kode_dpd: &KodeWilayah,
    ) -> Result<u16, GagalAmbilUrutan> {
        let mut semua = self.terakhir.lock().unwrap();
        let terakhir = semua
            .entry((*tanggal, kode_dpd.nilai().to_owned()))
            .or_insert(0);
        if *terakhir >= URUTAN_TERAKHIR {
            return Err(GagalAmbilUrutan::Habis);
        }
        *terakhir += 1;
        Ok(*terakhir)
    }
}

/// Santri tersimpan di memori: ID, NIK, dan kab/kota domisili untuk cek cakupan foto.
#[derive(Default)]
pub struct RepositoriSantriMemori {
    tersimpan: Mutex<Vec<SantriTersimpan>>,
    gagal: Mutex<Option<GagalSimpanSantri>>,
}

pub struct SantriTersimpan {
    pub id: String,
    pub nomor: String,
    pub nik: String,
    pub dpd_pendaftar_id: Option<String>,
    pub foto_path: String,
    pub persetujuan_oleh: String,
    pub kode_kabkota: KodeWilayah,
    pub berlaku_sejak: Tanggal,
    pub nama: String,
    pub jenis_kelamin: JenisKelamin,
    pub tanggal_lahir: Tanggal,
    pub sebelumnya: Option<u32>,
}

impl RepositoriSantriMemori {
    /// Simpan berikutnya gagal dengan galat itu, misalnya NIK yang didaftarkan bersamaan.
    pub fn gagal_dengan(galat: GagalSimpanSantri) -> Self {
        Self {
            gagal: Mutex::new(Some(galat)),
            ..Self::default()
        }
    }

    pub fn tambahkan(&self, santri: SantriTersimpan) {
        self.tersimpan.lock().unwrap().push(santri);
    }

    pub fn semua<T>(&self, ambil: impl Fn(&SantriTersimpan) -> T) -> Vec<T> {
        self.tersimpan.lock().unwrap().iter().map(ambil).collect()
    }
}

impl RepositoriSantri for &RepositoriSantriMemori {
    async fn simpan(&self, santri: &SantriBaru) -> Result<String, GagalSimpanSantri> {
        if let Some(galat) = self.gagal.lock().unwrap().take() {
            return Err(galat);
        }
        let mut semua = self.tersimpan.lock().unwrap();
        let id = format!("santri-{}", semua.len() + 1);
        semua.push(SantriTersimpan::dari(&id, santri));
        Ok(id)
    }

    async fn cari(
        &self,
        kata: &KataKunciSantri,
        cakupan: &CakupanWilayah,
    ) -> Result<HasilCari, GalatPenyimpanan> {
        let semua = self.tersimpan.lock().unwrap();
        let cocok = semua
            .iter()
            .filter(|s| cakupan.is_mencakup(&s.kode_kabkota) && s.is_cocok(kata));
        let mut santri: Vec<_> = cocok.map(SantriTersimpan::ringkasan).collect();
        let ada_lainnya = santri.len() > BATAS_HASIL_CARI;
        santri.truncate(BATAS_HASIL_CARI);
        Ok(HasilCari {
            santri,
            ada_lainnya,
        })
    }

    async fn profil(
        &self,
        id: &str,
        cakupan: &CakupanWilayah,
    ) -> Result<Option<ProfilSantri>, GalatPenyimpanan> {
        let semua = self.tersimpan.lock().unwrap();
        let santri = semua.iter().find(|s| s.id == id);
        let santri = santri.filter(|s| cakupan.is_mencakup(&s.kode_kabkota));
        Ok(santri.map(SantriTersimpan::profil))
    }

    async fn daftar(
        &self,
        filter: &FilterDaftar,
        cakupan: &CakupanWilayah,
    ) -> Result<HalamanDaftar, GalatPenyimpanan> {
        let semua = self.tersimpan.lock().unwrap();
        let cocok = semua
            .iter()
            .filter(|s| cakupan.is_mencakup(&s.kode_kabkota) && s.is_tersaring(filter.saringan));
        let lewati = (filter.halaman.saturating_sub(1) * UKURAN_HALAMAN_DAFTAR) as usize;
        let mut santri: Vec<_> = cocok.skip(lewati).map(SantriTersimpan::baris).collect();
        let ada_berikutnya = santri.len() > UKURAN_HALAMAN_DAFTAR as usize;
        santri.truncate(UKURAN_HALAMAN_DAFTAR as usize);
        Ok(HalamanDaftar {
            santri,
            ada_berikutnya,
        })
    }

    async fn path_foto(
        &self,
        id: &str,
        cakupan: &CakupanWilayah,
    ) -> Result<Option<String>, GalatPenyimpanan> {
        let semua = self.tersimpan.lock().unwrap();
        let santri = semua.iter().find(|santri| santri.id == id);
        let santri = santri.filter(|santri| cakupan.is_mencakup(&santri.kode_kabkota));
        Ok(santri.map(|santri| santri.foto_path.clone()))
    }
}

impl SantriTersimpan {
    fn dari(id: &str, santri: &SantriBaru) -> Self {
        Self {
            id: id.to_owned(),
            nomor: santri.nomor.nilai().to_owned(),
            nik: santri.nik.nilai().to_owned(),
            dpd_pendaftar_id: santri.dpd_pendaftar_id.clone(),
            foto_path: santri.foto_path.clone(),
            persetujuan_oleh: santri.persetujuan.oleh.clone(),
            kode_kabkota: santri.domisili.kode_kabkota.clone(),
            berlaku_sejak: santri.domisili.berlaku_sejak,
            nama: santri.data.nama.clone(),
            jenis_kelamin: santri.jenis_kelamin,
            tanggal_lahir: santri.tanggal_lahir,
            sebelumnya: santri.jumlah_kedatangan_sebelumnya,
        }
    }

    fn is_cocok(&self, kata: &KataKunciSantri) -> bool {
        match kata {
            KataKunciSantri::Nomor(nomor) => self.nomor == nomor.nilai(),
            KataKunciSantri::Nik(nik) => self.nik == nik.nilai(),
            KataKunciSantri::NamaTanggalLahir {
                nama,
                tanggal_lahir,
            } => {
                let nama = nama.to_lowercase();
                self.tanggal_lahir == *tanggal_lahir && self.nama.to_lowercase().contains(&nama)
            }
        }
    }

    /// Foto atau NIK kosong dianggap belum ada.
    fn is_tersaring(&self, saringan: SaringanDaftar) -> bool {
        let is_belum_diisi = self.sebelumnya.is_none();
        match saringan {
            SaringanDaftar::Semua => true,
            SaringanDaftar::KedatanganBelumDiisi => is_belum_diisi,
            SaringanDaftar::BelumLengkap => {
                is_belum_diisi || self.foto_path.is_empty() || self.nik.is_empty()
            }
        }
    }

    fn profil(&self) -> ProfilSantri {
        ProfilSantri {
            santri: self.ringkasan(),
            tempat_lahir: None,
            status_nik: StatusNik::ValidLokal,
            is_ada_foto: true,
            domisili: None,
            riwayat_domisili: Vec::new(),
            data_diri: DataDiriProfil {
                nik: Some(self.nik.clone()),
                ..DataDiriProfil::default()
            },
            kedatangan: KedatanganProfil {
                sebelumnya: self.sebelumnya,
                ..KedatanganProfil::default()
            },
        }
    }

    fn baris(&self) -> BarisDaftar {
        BarisDaftar {
            santri: self.ringkasan(),
            sebelumnya: self.sebelumnya,
        }
    }

    fn ringkasan(&self) -> RingkasanSantri {
        RingkasanSantri {
            id: self.id.clone(),
            nomor: Some(self.nomor.clone()),
            nama: self.nama.clone(),
            jenis_kelamin: self.jenis_kelamin,
            tanggal_lahir: Some(self.tanggal_lahir),
            nama_kabkota: Some(self.kode_kabkota.nilai().to_owned()),
        }
    }
}

/// File foto di memori: path yang masih ada.
#[derive(Default)]
pub struct PenyimpanFotoMemori {
    file: Mutex<Vec<String>>,
}

impl PenyimpanFotoMemori {
    pub fn path(&self) -> Vec<String> {
        self.file.lock().unwrap().clone()
    }
}

impl PenyimpanFoto for &PenyimpanFotoMemori {
    async fn simpan(&self, _isi: &[u8]) -> Result<String, GalatPenyimpanan> {
        let mut file = self.file.lock().unwrap();
        let path = format!("foto-santri/{}.jpg", file.len() + 1);
        file.push(path.clone());
        Ok(path)
    }

    async fn hapus(&self, path: &str) -> Result<(), GalatPenyimpanan> {
        self.file.lock().unwrap().retain(|ada| ada != path);
        Ok(())
    }
}
