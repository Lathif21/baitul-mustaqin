use crate::bersama::Tanggal;

use super::pendaftaran::{
    AlamatRapi, BidangSantri, DataSantriBaru, GalatBidang, IsianDomisili, IsianSah, Kontak,
};
use super::{Email, NoHp};

const NAMA_WAJIB: GalatBidang = GalatBidang::kode(BidangSantri::Nama, "nama_wajib");
const TEMPAT_LAHIR_WAJIB: GalatBidang =
    GalatBidang::kode(BidangSantri::TempatLahir, "tempat_lahir_wajib");
const LAHIR_DI_MASA_DEPAN: GalatBidang =
    GalatBidang::kode(BidangSantri::TanggalLahir, "tanggal_lahir_di_masa_depan");
const RT_TIDAK_VALID: GalatBidang = GalatBidang::kode(BidangSantri::Rt, "rt_tidak_valid");
const RW_TIDAK_VALID: GalatBidang = GalatBidang::kode(BidangSantri::Rw, "rw_tidak_valid");
const PERSETUJUAN_WAJIB: GalatBidang =
    GalatBidang::kode(BidangSantri::Persetujuan, "persetujuan_wajib");

/// Nama, tempat dan tanggal lahir, serta kontak: diperiksa sama saat daftar dan ubah (D-100).
pub struct IsianIdentitas<'a> {
    pub nama: &'a str,
    pub tempat_lahir: &'a str,
    pub tanggal_lahir: Tanggal,
    pub no_hp: &'a str,
    pub email: Option<&'a str>,
}

/// Identitas yang sudah rapi.
pub struct IdentitasSah {
    pub nama: String,
    pub tempat_lahir: String,
    pub kontak: Kontak,
}

/// Pemeriksaan isian tanpa data lain (SAN-01); semua kesalahan dikembalikan sekaligus.
pub fn periksa_isian(
    data: &DataSantriBaru,
    hari_ini: Tanggal,
) -> Result<IsianSah, Vec<GalatBidang>> {
    let mut p = Pemeriksa::default();
    let isian = identitas_pendaftaran(data);
    let (nama, tempat_lahir) = p.identitas(&isian, hari_ini);
    let kontak = p.kontak(&isian);
    let alamat = p.alamat(&data.domisili);
    if !data.persetujuan {
        p.galat.push(PERSETUJUAN_WAJIB);
    }
    match kontak {
        Some(kontak) if p.galat.is_empty() => Ok(IsianSah {
            nama,
            tempat_lahir,
            kontak,
            pekerjaan: teks_opsional(data.pekerjaan.as_deref()),
            alamat,
        }),
        Some(_) | None => Err(p.galat),
    }
}

fn identitas_pendaftaran(data: &DataSantriBaru) -> IsianIdentitas<'_> {
    IsianIdentitas {
        nama: &data.nama,
        tempat_lahir: &data.tempat_lahir,
        tanggal_lahir: data.tanggal_lahir,
        no_hp: &data.no_hp,
        email: data.email.as_deref(),
    }
}

/// Identitas dan kontak saja (D-100); semua kesalahan dikembalikan sekaligus.
pub fn periksa_identitas(
    isian: &IsianIdentitas<'_>,
    hari_ini: Tanggal,
) -> Result<IdentitasSah, Vec<GalatBidang>> {
    let mut p = Pemeriksa::default();
    let (nama, tempat_lahir) = p.identitas(isian, hari_ini);
    match p.kontak(isian) {
        Some(kontak) if p.galat.is_empty() => Ok(IdentitasSah {
            nama,
            tempat_lahir,
            kontak,
        }),
        Some(_) | None => Err(p.galat),
    }
}

/// RT dan RW domisili diperiksa, teks kosong menjadi `None` (SAN-01, SAN-04).
pub fn rapikan_alamat(domisili: &IsianDomisili) -> Result<AlamatRapi, Vec<GalatBidang>> {
    let mut p = Pemeriksa::default();
    let alamat = p.alamat(domisili);
    if p.galat.is_empty() {
        Ok(alamat)
    } else {
        Err(p.galat)
    }
}

#[derive(Default)]
struct Pemeriksa {
    galat: Vec<GalatBidang>,
}

impl Pemeriksa {
    /// Nama dan tempat lahir wajib; tanggal lahir tidak boleh setelah hari ini.
    fn identitas(&mut self, isian: &IsianIdentitas<'_>, hari_ini: Tanggal) -> (String, String) {
        let nama = self.wajib(isian.nama, NAMA_WAJIB);
        let tempat_lahir = self.wajib(isian.tempat_lahir, TEMPAT_LAHIR_WAJIB);
        if isian.tanggal_lahir > hari_ini {
            self.galat.push(LAHIR_DI_MASA_DEPAN);
        }
        (nama, tempat_lahir)
    }

    fn wajib(&mut self, isian: &str, bila_kosong: GalatBidang) -> String {
        let rapi = isian.trim();
        if rapi.is_empty() {
            self.galat.push(bila_kosong);
        }
        rapi.to_owned()
    }

    /// Email boleh kosong; email yang salah dicatat.
    fn kontak(&mut self, isian: &IsianIdentitas<'_>) -> Option<Kontak> {
        let no_hp = NoHp::dari(isian.no_hp);
        let no_hp = no_hp.map_err(|g| self.galat.push(GalatBidang::baru(BidangSantri::NoHp, &g)));
        let email = teks_opsional(isian.email).map(|isi| Email::dari(&isi));
        let email = email.transpose().map_err(|g| {
            self.galat.push(GalatBidang::baru(BidangSantri::Email, &g));
        });
        Some(Kontak {
            no_hp: no_hp.ok()?,
            email: email.ok()?,
        })
    }

    fn alamat(&mut self, domisili: &IsianDomisili) -> AlamatRapi {
        AlamatRapi {
            alamat_detail: teks_opsional(domisili.alamat_detail.as_deref()),
            rt: self.angka_wilayah(domisili.rt.as_deref(), RT_TIDAK_VALID),
            rw: self.angka_wilayah(domisili.rw.as_deref(), RW_TIDAK_VALID),
        }
    }

    /// RT dan RW: 1–3 angka, boleh kosong.
    fn angka_wilayah(&mut self, isian: Option<&str>, bila_salah: GalatBidang) -> Option<String> {
        let isi = teks_opsional(isian)?;
        if isi.len() > 3 || !isi.bytes().all(|b| b.is_ascii_digit()) {
            self.galat.push(bila_salah);
        }
        Some(isi)
    }
}

pub(super) fn teks_opsional(isian: Option<&str>) -> Option<String> {
    isian
        .map(str::trim)
        .filter(|isi| !isi.is_empty())
        .map(str::to_owned)
}

#[cfg(test)]
#[path = "periksa_isian_tests.rs"]
mod tests;
