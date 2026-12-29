//! Adaptor API pos server (D-78) lewat `KlienServer`, dan brankas token di Credential Manager.

use serde_json::{Value, json};

use crate::jaringan::{GalatServer, KlienServer, simpan_token};
use crate::sinkron::domain::{
    AksiAntre, DataSantri, GagalSinkron, HalamanTarik, HasilAksi, HasilKirim, Perangkat, TabelTarik,
};
use crate::sinkron::port::{BrankasToken, ServerSinkron};

pub struct ServerSinkronUreq<'a> {
    pub klien: &'a KlienServer,
}

impl ServerSinkron for ServerSinkronUreq<'_> {
    async fn perangkat(&self) -> Result<Perangkat, GagalSinkron> {
        let isi = self.klien.get_json("/perangkat", &[])?;
        Ok(Perangkat {
            id: teks(&isi["id"])?,
            nama: teks(&isi["nama"])?,
        })
    }

    async fn kirim(&self, aksi: &[AksiAntre]) -> Result<Vec<HasilKirim>, GagalSinkron> {
        let daftar: Vec<Value> = aksi.iter().map(json_aksi).collect();
        let isi = self.klien.post_json("/aksi", &json!({ "aksi": daftar }))?;
        let hasil = isi["hasil"].as_array().ok_or_else(tidak_terbaca)?;
        hasil.iter().map(baca_hasil).collect()
    }

    async fn tarik(
        &self,
        tabel: TabelTarik,
        cursor: Option<&str>,
    ) -> Result<HalamanTarik, GagalSinkron> {
        let query: Vec<(&str, &str)> = cursor.map(|c| ("cursor", c)).into_iter().collect();
        let jalur = format!("/tarik/{}", tabel.nama());
        let isi = self.klien.get_json(&jalur, &query)?;
        Ok(HalamanTarik {
            baris: daftar(&isi["data"])?,
            cursor: isi["cursor"].as_str().map(str::to_owned),
            is_selesai: isi["selesai"].as_bool().ok_or_else(tidak_terbaca)?,
        })
    }

    async fn santri(&self, santri_id: &str) -> Result<Option<DataSantri>, GagalSinkron> {
        let isi = match self.klien.get_json(&format!("/santri/{santri_id}"), &[]) {
            Err(GalatServer::Ditolak { status: 404, .. }) => return Ok(None),
            hasil => hasil?,
        };
        Ok(Some(DataSantri {
            santri: isi["santri"].clone(),
            izin: daftar(&isi["izin"])?,
            kedatangan: daftar(&isi["kedatangan"])?,
            penitipan: daftar(&isi["penitipan"])?,
        }))
    }

    async fn foto(&self, santri_id: &str) -> Result<Option<Vec<u8>>, GagalSinkron> {
        Ok(self.klien.get_biner(&format!("/santri/{santri_id}/foto"))?)
    }
}

impl From<GalatServer> for GagalSinkron {
    fn from(galat: GalatServer) -> Self {
        match galat {
            GalatServer::TidakTerjangkau => Self::TidakTerjangkau,
            GalatServer::TokenTidakSah => Self::TokenTidakSah,
            GalatServer::Ditolak { kode, status } if kode.is_empty() => {
                Self::Server(format!("status_{status}"))
            }
            GalatServer::Ditolak { kode, .. } => Self::Server(kode),
            GalatServer::IsiTidakTerbaca => tidak_terbaca(),
        }
    }
}

fn json_aksi(aksi: &AksiAntre) -> Value {
    json!({
        "id": aksi.id,
        "jenis": aksi.jenis,
        "terjadi_at": aksi.terjadi_at,
        "pengguna_id": aksi.pengguna_id,
        "isi": aksi.isi,
    })
}

fn baca_hasil(isi: &Value) -> Result<HasilKirim, GagalSinkron> {
    let hasil = match isi["status"].as_str() {
        Some("diterima") => HasilAksi::Diterima,
        Some("ditolak") => HasilAksi::Ditolak {
            kode: teks(&isi["kode"])?,
        },
        _ => return Err(tidak_terbaca()),
    };
    Ok(HasilKirim {
        id: teks(&isi["id"])?,
        hasil,
    })
}

fn daftar(isi: &Value) -> Result<Vec<Value>, GagalSinkron> {
    isi.as_array().cloned().ok_or_else(tidak_terbaca)
}

fn teks(isi: &Value) -> Result<String, GagalSinkron> {
    isi.as_str().map(str::to_owned).ok_or_else(tidak_terbaca)
}

fn tidak_terbaca() -> GagalSinkron {
    GagalSinkron::Server("jawaban_tidak_terbaca".to_owned())
}

pub struct BrankasKeyring;

impl BrankasToken for BrankasKeyring {
    fn simpan_token(&self, token: &str) -> Result<(), GagalSinkron> {
        simpan_token(token).map_err(|galat| GagalSinkron::Token(galat.to_string()))
    }
}
