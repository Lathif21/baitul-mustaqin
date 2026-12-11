//! Pemeriksaan isian pendaftaran sebelum ada yang ditulis: semua kesalahan dikumpulkan.

use crate::bersama::{GalatPenyimpanan, Tanggal};
use crate::features::akun::domain::CakupanWilayah;
use crate::features::dpd::domain::RepositoriDpd;
use crate::features::log::domain::{KonteksAksi, PencatatAktivitas};
use crate::features::nik::domain::{DataPembanding, Nik, RepositoriPemilikNik};
use crate::features::nik::use_cases::{GagalValidasiNik, IsianNik};
use crate::features::santri::domain::{
    BidangSantri, DataSantriBaru, GalatBidang, PenyimpanFoto, Persetujuan, RepositoriSantri,
    RepositoriUrutanNomor, periksa_foto, periksa_isian,
};
use crate::features::wilayah::domain::{KodeWilayah, RepositoriWilayah};

use super::super::periksa_desa::kabkota_desa;
use super::{DaftarkanSantri, GagalDaftarkanSantri, Pendaftar, Terperiksa};

const NIK_DIPAKAI: GalatBidang = GalatBidang::kode(BidangSantri::Nik, "nik_sudah_dipakai");
/// Pemilik NIK berada di wilayah pengguna; pesannya mengarahkan untuk mencari santri itu.
const NIK_DIPAKAI_DI_WILAYAH: GalatBidang =
    GalatBidang::kode(BidangSantri::Nik, "nik_sudah_dipakai_di_wilayah");

/// Kumpulan kesalahan isian; setiap pemeriksaan menambahkan kesalahannya ke sini.
#[derive(Default)]
struct Galat {
    bidang: Vec<GalatBidang>,
    pemilik_nik: Option<String>,
}

impl Galat {
    fn ambil<T>(&mut self, hasil: Result<T, Vec<GalatBidang>>) -> Option<T> {
        hasil.map_err(|galat| self.bidang.extend(galat)).ok()
    }

    fn gabung<T>(&mut self, hasil: Result<T, Galat>) -> Option<T> {
        hasil
            .map_err(|lain| {
                self.bidang.extend(lain.bidang);
                self.pemilik_nik = self.pemilik_nik.take().or(lain.pemilik_nik);
            })
            .ok()
    }

    fn ke_gagal(self) -> GagalDaftarkanSantri {
        GagalDaftarkanSantri::Isian {
            galat: self.bidang,
            pemilik_nik: self.pemilik_nik,
        }
    }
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
    pub(super) async fn periksa(
        &self,
        data: &DataSantriBaru,
        pendaftar: &Pendaftar<'_>,
    ) -> Result<Terperiksa, GagalDaftarkanSantri> {
        let persetujuan = persetujuan_dari(pendaftar.konteks)?;
        let hari_ini = Tanggal::wib_pada(persetujuan.waktu);
        let mut galat = Galat::default();
        let isian = galat.ambil(periksa_isian(data, hari_ini));
        galat.ambil(periksa_foto_santri(&data.foto));
        let wilayah = self.periksa_domisili_dan_nik(data, pendaftar.cakupan);
        match (isian, galat.gabung(wilayah.await?)) {
            (Some(isian), Some((kode_kabkota, nik))) if galat.bidang.is_empty() => Ok(Terperiksa {
                isian,
                nik,
                kode_kabkota,
                hari_ini,
                persetujuan,
            }),
            _ => Err(galat.ke_gagal()),
        }
    }

    async fn periksa_domisili_dan_nik(
        &self,
        data: &DataSantriBaru,
        cakupan: &CakupanWilayah,
    ) -> Result<Result<(KodeWilayah, Nik), Galat>, GalatPenyimpanan> {
        let desa = kabkota_desa(&self.port.wilayah, &data.domisili.kode_desa, cakupan).await?;
        let nik = self.periksa_nik(data, cakupan).await?;
        let mut galat = Galat::default();
        Ok(match (galat.ambil(desa), galat.gabung(nik)) {
            (Some(kabkota), Some(nik)) => Ok((kabkota, nik)),
            _ => Err(galat),
        })
    }

    async fn periksa_nik(
        &self,
        data: &DataSantriBaru,
        cakupan: &CakupanWilayah,
    ) -> Result<Result<Nik, Galat>, GalatPenyimpanan> {
        let isian = IsianNik {
            nik: data.nik.clone(),
            pembanding: DataPembanding {
                tanggal_lahir: data.tanggal_lahir,
                jenis_kelamin: data.jenis_kelamin,
            },
            santri_id: None,
        };
        match self.port.validasi_nik.jalankan(&isian, cakupan).await {
            Ok(nik) => Ok(Ok(nik)),
            Err(GagalValidasiNik::Penyimpanan(galat)) => Err(galat),
            Err(galat) => Ok(Err(Galat {
                bidang: galat_nik(&galat),
                pemilik_nik: pemilik_terlihat(galat),
            })),
        }
    }
}

/// Persetujuan dicatat atas nama pengguna yang login, pada waktu pendaftaran (PRIV-02).
fn persetujuan_dari(konteks: &KonteksAksi) -> Result<Persetujuan, GagalDaftarkanSantri> {
    let oleh = konteks.pengguna_id.clone();
    let oleh = oleh.ok_or(GagalDaftarkanSantri::TanpaPencatat)?;
    Ok(Persetujuan {
        oleh,
        waktu: konteks.waktu,
    })
}

fn periksa_foto_santri(isi: &[u8]) -> Result<(), Vec<GalatBidang>> {
    match periksa_foto(isi) {
        Ok(_) => Ok(()),
        Err(galat) => Err(vec![GalatBidang::baru(BidangSantri::Foto, &galat)]),
    }
}

fn galat_nik(galat: &GagalValidasiNik) -> Vec<GalatBidang> {
    match galat {
        GagalValidasiNik::BukanEnamBelasDigit(galat) => {
            vec![GalatBidang::baru(BidangSantri::Nik, galat)]
        }
        GagalValidasiNik::TidakCocok(bagian) => bagian
            .iter()
            .map(|bagian| GalatBidang::baru(BidangSantri::Nik, bagian))
            .collect(),
        GagalValidasiNik::SudahDipakai { santri_id: Some(_) } => vec![NIK_DIPAKAI_DI_WILAYAH],
        GagalValidasiNik::SudahDipakai { santri_id: None } => vec![NIK_DIPAKAI],
        GagalValidasiNik::Penyimpanan(galat) => vec![GalatBidang::baru(BidangSantri::Nik, galat)],
    }
}

/// Pemilik NIK yang terlihat oleh pengguna, untuk tautan ke profilnya (NIK-02).
fn pemilik_terlihat(galat: GagalValidasiNik) -> Option<String> {
    match galat {
        GagalValidasiNik::SudahDipakai { santri_id } => santri_id,
        GagalValidasiNik::BukanEnamBelasDigit(_)
        | GagalValidasiNik::TidakCocok(_)
        | GagalValidasiNik::Penyimpanan(_) => None,
    }
}
