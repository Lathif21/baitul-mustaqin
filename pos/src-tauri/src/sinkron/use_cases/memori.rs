//! Palsu di memori untuk tes use case sinkron.

use std::collections::HashMap;
use std::sync::Mutex;

use jiff::Timestamp;

use crate::penyimpanan::infrastructure::GalatPenyimpanan;
use crate::sinkron::domain::{
    AksiAntre, AksiDitolak, DataSantri, GagalSinkron, HalamanTarik, HasilAksi, HasilKirim,
    PengaturanPerangkat, Perangkat, TabelTarik,
};
use crate::sinkron::port::{
    BrankasToken, FolderFoto, PenyimpananAntrean, PenyimpananCatatanFoto, PenyimpananPengaturan,
    PenyimpananSalinan, ServerSinkron,
};

type HasilLokal<T> = Result<T, GalatPenyimpanan>;

/// Server palsu: halaman tarik per tabel diindeks cursor `"1"`, `"2"`, …
#[derive(Default)]
pub struct ServerPalsu {
    pub perangkat: Option<Perangkat>,
    pub is_offline: bool,
    pub tolak: HashMap<String, String>,
    pub halaman: HashMap<&'static str, Vec<HalamanTarik>>,
    pub santri: HashMap<String, DataSantri>,
    pub foto: HashMap<String, Vec<u8>>,
    pub kiriman: Mutex<Vec<Vec<String>>>,
    pub santri_diminta: Mutex<Vec<String>>,
}

impl ServerPalsu {
    fn online(&self) -> Result<(), GagalSinkron> {
        if self.is_offline {
            return Err(GagalSinkron::TidakTerjangkau);
        }
        Ok(())
    }

    fn hasil(&self, aksi: &AksiAntre) -> HasilKirim {
        let hasil = match self.tolak.get(&aksi.id) {
            Some(kode) => HasilAksi::Ditolak { kode: kode.clone() },
            None => HasilAksi::Diterima,
        };
        HasilKirim {
            id: aksi.id.clone(),
            hasil,
        }
    }
}

impl ServerSinkron for ServerPalsu {
    async fn perangkat(&self) -> Result<Perangkat, GagalSinkron> {
        self.online()?;
        self.perangkat.clone().ok_or(GagalSinkron::TokenTidakSah)
    }

    async fn kirim(&self, aksi: &[AksiAntre]) -> Result<Vec<HasilKirim>, GagalSinkron> {
        self.online()?;
        let id = aksi.iter().map(|satu| satu.id.clone()).collect();
        self.kiriman.lock().unwrap().push(id);
        Ok(aksi.iter().map(|satu| self.hasil(satu)).collect())
    }

    async fn tarik(
        &self,
        tabel: TabelTarik,
        cursor: Option<&str>,
    ) -> Result<HalamanTarik, GagalSinkron> {
        self.online()?;
        let indeks: usize = cursor.map_or(0, |cursor| cursor.parse().unwrap());
        let halaman = self
            .halaman
            .get(tabel.nama())
            .and_then(|daftar| daftar.get(indeks));
        Ok(halaman.cloned().unwrap_or(HalamanTarik {
            baris: Vec::new(),
            cursor: cursor.map(str::to_owned),
            is_selesai: true,
        }))
    }

    async fn santri(&self, santri_id: &str) -> Result<Option<DataSantri>, GagalSinkron> {
        self.online()?;
        self.santri_diminta
            .lock()
            .unwrap()
            .push(santri_id.to_owned());
        Ok(self.santri.get(santri_id).cloned())
    }

    async fn foto(&self, santri_id: &str) -> Result<Option<Vec<u8>>, GagalSinkron> {
        self.online()?;
        Ok(self.foto.get(santri_id).cloned())
    }
}

#[derive(Default)]
pub struct Keadaan {
    pub antrean: Vec<AksiAntre>,
    pub ditinjau: Vec<AksiDitolak>,
    pub kedatangan: HashMap<String, String>,
    pub cursor: HashMap<&'static str, String>,
    pub baris: HashMap<&'static str, usize>,
    pub santri_diganti: Vec<String>,
    pub santri_dihapus: Vec<String>,
    pub perlu_foto: Vec<String>,
    pub foto: HashMap<String, String>,
    pub pengaturan: Option<PengaturanPerangkat>,
}

#[derive(Default)]
pub struct LokalMemori(pub Mutex<Keadaan>);

impl LokalMemori {
    pub fn keadaan(&self) -> std::sync::MutexGuard<'_, Keadaan> {
        self.0.lock().unwrap()
    }
}

impl PenyimpananAntrean for LokalMemori {
    async fn antrean(&self, batas: usize) -> HasilLokal<Vec<AksiAntre>> {
        Ok(self.keadaan().antrean.iter().take(batas).cloned().collect())
    }

    async fn jumlah_antrean(&self) -> HasilLokal<u32> {
        Ok(u32::try_from(self.keadaan().antrean.len()).unwrap())
    }

    async fn selesaikan(&self, hasil: &[HasilKirim], _sekarang: Timestamp) -> HasilLokal<()> {
        let mut keadaan = self.keadaan();
        for satu in hasil {
            let posisi = keadaan.antrean.iter().position(|aksi| aksi.id == satu.id);
            let aksi = keadaan.antrean.remove(posisi.unwrap());
            if let HasilAksi::Ditolak { kode } = &satu.hasil {
                keadaan.ditinjau.push(AksiDitolak {
                    id: aksi.id,
                    jenis: aksi.jenis,
                    terjadi_at: aksi.terjadi_at,
                    kode: kode.clone(),
                });
            }
        }
        Ok(())
    }

    async fn santri_kedatangan(&self, kedatangan_id: &str) -> HasilLokal<Option<String>> {
        Ok(self.keadaan().kedatangan.get(kedatangan_id).cloned())
    }

    async fn perlu_ditinjau(&self) -> HasilLokal<Vec<AksiDitolak>> {
        Ok(self.keadaan().ditinjau.clone())
    }

    async fn hapus_tinjauan(&self, aksi_id: &str) -> HasilLokal<()> {
        self.keadaan().ditinjau.retain(|aksi| aksi.id != aksi_id);
        Ok(())
    }
}

impl PenyimpananSalinan for LokalMemori {
    async fn cursor(&self, tabel: TabelTarik) -> HasilLokal<Option<String>> {
        Ok(self.keadaan().cursor.get(tabel.nama()).cloned())
    }

    async fn terapkan(&self, tabel: TabelTarik, halaman: &HalamanTarik) -> HasilLokal<()> {
        let mut keadaan = self.keadaan();
        *keadaan.baris.entry(tabel.nama()).or_default() += halaman.baris.len();
        if let Some(cursor) = &halaman.cursor {
            keadaan.cursor.insert(tabel.nama(), cursor.clone());
        }
        Ok(())
    }

    async fn ganti_santri(&self, data: &DataSantri) -> HasilLokal<()> {
        let id = data.santri["id"].as_str().unwrap().to_owned();
        self.keadaan().santri_diganti.push(id);
        Ok(())
    }

    async fn hapus_santri(&self, santri_id: &str) -> HasilLokal<()> {
        self.keadaan().santri_dihapus.push(santri_id.to_owned());
        Ok(())
    }
}

impl PenyimpananCatatanFoto for LokalMemori {
    async fn santri_perlu_foto(&self) -> HasilLokal<Vec<String>> {
        Ok(self.keadaan().perlu_foto.clone())
    }

    async fn catat_foto(&self, santri_id: &str, path: &str) -> HasilLokal<()> {
        let mut keadaan = self.keadaan();
        keadaan.foto.insert(santri_id.to_owned(), path.to_owned());
        Ok(())
    }

    async fn hapus_catatan_foto(&self, santri_id: &str) -> HasilLokal<()> {
        self.keadaan().foto.remove(santri_id);
        Ok(())
    }
}

impl PenyimpananPengaturan for LokalMemori {
    async fn baca_pengaturan(&self) -> HasilLokal<Option<PengaturanPerangkat>> {
        Ok(self.keadaan().pengaturan.clone())
    }

    async fn simpan_pengaturan(&self, pengaturan: &PengaturanPerangkat) -> HasilLokal<()> {
        self.keadaan().pengaturan = Some(pengaturan.clone());
        Ok(())
    }

    async fn catat_sinkron(&self, sekarang: Timestamp) -> HasilLokal<()> {
        if let Some(pengaturan) = self.keadaan().pengaturan.as_mut() {
            pengaturan.sinkron_terakhir_at = Some(sekarang);
        }
        Ok(())
    }
}

#[derive(Default)]
pub struct FolderPalsu {
    pub isi: Mutex<Vec<String>>,
    pub dihapus: Mutex<Vec<String>>,
}

impl FolderFoto for FolderPalsu {
    fn daftar(&self) -> Result<Vec<String>, GagalSinkron> {
        Ok(self.isi.lock().unwrap().clone())
    }

    fn tulis(&self, santri_id: &str, _isi: &[u8]) -> Result<String, GagalSinkron> {
        self.isi.lock().unwrap().push(santri_id.to_owned());
        Ok(format!("foto/{santri_id}"))
    }

    fn hapus(&self, santri_id: &str) -> Result<(), GagalSinkron> {
        self.isi.lock().unwrap().retain(|satu| satu != santri_id);
        self.dihapus.lock().unwrap().push(santri_id.to_owned());
        Ok(())
    }
}

#[derive(Default)]
pub struct BrankasPalsu(pub Mutex<Option<String>>);

impl BrankasToken for BrankasPalsu {
    fn simpan_token(&self, token: &str) -> Result<(), GagalSinkron> {
        *self.0.lock().unwrap() = Some(token.to_owned());
        Ok(())
    }
}
