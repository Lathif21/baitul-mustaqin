//! API pos (OFF-02, D-78): perangkat mengirim aksi berurutan, paling banyak `BATAS_KIRIMAN`
//! sekaligus. Setiap aksi diproses dalam transaksinya sendiri dan dibalas `diterima` atau
//! `ditolak` dengan kode. Kiriman yang bentuknya tidak bisa dibaca ditolak utuh (422) tanpa
//! menyimpan apa pun, karena perangkat perlu memperbaikinya, bukan meninjaunya.

use laravel::db;
use laravel::http::Request;
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::bersama::KodeKesalahan;
use crate::features::akun::domain::PerangkatPos;
use crate::features::kedatangan::infrastructure::RepositoriKedatanganDatabase;
use crate::features::log::infrastructure::RepositoriLogDatabase;
use crate::features::penitipan::infrastructure::{
    RepositoriJenisBarangDatabase, RepositoriPenitipanDatabase,
};
use crate::features::sinkron::domain::{AksiPerangkat, BATAS_KIRIMAN, HasilAksi};
use crate::features::sinkron::infrastructure::{
    PemeriksaPenggunaDatabase, PenanganJenisBarangPenitipan, PenanganKedatanganPos,
    RepositoriAksiDatabase,
};
use crate::features::sinkron::use_cases::{PortTerimaAksi, TerimaAksi};
use crate::waktu::ke_waktu_sistem;

use super::isi_aksi::baca_isi;

#[derive(Deserialize)]
struct Kiriman {
    aksi: Vec<AksiMentah>,
}

#[derive(Deserialize)]
struct AksiMentah {
    id: Uuid,
    jenis: String,
    terjadi_at: String,
    pengguna_id: Uuid,
    isi: Value,
}

pub async fn kirim(request: Request) -> laravel::Result<Response> {
    let Some(perangkat) = request.extension::<PerangkatPos>() else {
        return Err(laravel::abort(401));
    };
    let Some(daftar) = baca_kiriman(&request, &perangkat.id) else {
        return Ok(kiriman_tidak_sah());
    };
    let terima = terima_aksi();
    let mut hasil = Vec::with_capacity(daftar.len());
    for aksi in &daftar {
        let satu = db::transaction(async |_| Ok(terima.jalankan(aksi).await?)).await?;
        hasil.push(json_hasil(&aksi.id, &satu));
    }
    Ok(Json(json!({ "hasil": hasil })).into_response())
}

type PenanganKedatanganDatabase = PenanganKedatanganPos<
    RepositoriKedatanganDatabase,
    RepositoriPenitipanDatabase,
    RepositoriJenisBarangDatabase,
    RepositoriLogDatabase,
>;

type TerimaAksiDatabase = TerimaAksi<
    RepositoriAksiDatabase,
    PemeriksaPenggunaDatabase,
    PenanganJenisBarangPenitipan<RepositoriJenisBarangDatabase, RepositoriLogDatabase>,
    PenanganKedatanganDatabase,
>;

fn terima_aksi() -> TerimaAksiDatabase {
    TerimaAksi::new(PortTerimaAksi {
        aksi: RepositoriAksiDatabase,
        pengguna: PemeriksaPenggunaDatabase,
        jenis_barang: PenanganJenisBarangPenitipan {
            jenis_barang: RepositoriJenisBarangDatabase,
            log: RepositoriLogDatabase,
        },
        kedatangan: PenanganKedatanganPos {
            kedatangan: RepositoriKedatanganDatabase,
            penitipan: RepositoriPenitipanDatabase,
            jenis_barang: RepositoriJenisBarangDatabase,
            log: RepositoriLogDatabase,
        },
    })
}

fn baca_kiriman(request: &Request, perangkat_id: &str) -> Option<Vec<AksiPerangkat>> {
    let isi = request.content()?;
    let kiriman: Kiriman = serde_json::from_slice(isi).ok()?;
    if kiriman.aksi.is_empty() || kiriman.aksi.len() > BATAS_KIRIMAN {
        return None;
    }
    let baca = |mentah: AksiMentah| baca_aksi(mentah, perangkat_id);
    kiriman.aksi.into_iter().map(baca).collect()
}

fn baca_aksi(mentah: AksiMentah, perangkat_id: &str) -> Option<AksiPerangkat> {
    let terjadi_at = mentah.terjadi_at.parse::<Timestamp>().ok()?;
    Some(AksiPerangkat {
        id: mentah.id.to_string(),
        perangkat_id: perangkat_id.to_owned(),
        pengguna_id: mentah.pengguna_id.to_string(),
        terjadi_at: ke_waktu_sistem(terjadi_at),
        isi: baca_isi(&mentah.jenis, &mentah.isi),
        isi_mentah: mentah.isi.to_string(),
        jenis: mentah.jenis,
    })
}

fn json_hasil(id: &str, hasil: &HasilAksi) -> Value {
    match hasil {
        HasilAksi::Diterima { jenis_barang_id } => {
            let isi = jenis_barang_id
                .as_ref()
                .map(|id| json!({ "jenis_barang_id": id }));
            json!({ "id": id, "status": "diterima", "hasil": isi })
        }
        HasilAksi::Ditolak(penolakan) => {
            json!({ "id": id, "status": "ditolak", "kode": penolakan.kode() })
        }
    }
}

fn kiriman_tidak_sah() -> Response {
    let isi = json!({
        "kode": "kiriman_tidak_sah",
        "pesan": "Kiriman aksi tidak bisa dibaca atau berisi lebih dari 50 aksi.",
    });
    (StatusCode::UNPROCESSABLE_ENTITY, Json(isi)).into_response()
}
