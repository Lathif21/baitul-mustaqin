//! Pemeriksaan isian pendaftaran sebelum ada yang ditulis: semua kesalahan dikumpulkan.

use crate::bersama::Tanggal;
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

use super::super::periksa_desa::{HasilPeriksa, kabkota_desa};
use super::{DaftarkanSantri, GagalDaftarkanSantri, Pendaftar, Terperiksa};

const NIK_DIPAKAI: GalatBidang = GalatBidang::kode(BidangSantri::Nik, "nik_sudah_dipakai");
/// Pemilik NIK berada di wilayah pengguna; pesannya mengarahkan untuk mencari santri itu.
const NIK_DIPAKAI_DI_WILAYAH: GalatBidang =
    GalatBidang::kode(BidangSantri::Nik, "nik_sudah_dipakai_di_wilayah");

/// Kumpulan kesalahan isian; setiap pemeriksaan menambahkan kesalahannya ke sini.
#[derive(Default)]
struct Galat(Vec<GalatBidang>);

impl Galat {
    fn ambil<T>(&mut self, hasil: Result<T, Vec<GalatBidang>>) -> Option<T> {
        hasil.map_err(|galat| self.0.extend(galat)).ok()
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
        match (isian, galat.ambil(wilayah.await?)) {
            (Some(isian), Some((kode_kabkota, nik))) if galat.0.is_empty() => Ok(Terperiksa {
                isian,
                nik,
                kode_kabkota,
                hari_ini,
                persetujuan,
            }),
            _ => Err(GagalDaftarkanSantri::Isian(galat.0)),
        }
    }

    async fn periksa_domisili_dan_nik(
        &self,
        data: &DataSantriBaru,
        cakupan: &CakupanWilayah,
    ) -> HasilPeriksa<(KodeWilayah, Nik)> {
        let desa = kabkota_desa(&self.port.wilayah, &data.domisili.kode_desa, cakupan).await?;
        let nik = self.periksa_nik(data, cakupan).await?;
        Ok(match (desa, nik) {
            (Ok(kabkota), Ok(nik)) => Ok((kabkota, nik)),
            (desa, nik) => Err(desa.err().into_iter().chain(nik.err()).flatten().collect()),
        })
    }

    async fn periksa_nik(
        &self,
        data: &DataSantriBaru,
        cakupan: &CakupanWilayah,
    ) -> HasilPeriksa<Nik> {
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
            Err(galat) => Ok(Err(galat_nik(&galat))),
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
