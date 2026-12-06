use laravel::db;
use laravel::time::Timestamp;

use crate::bersama::GalatPenyimpanan;

use super::domain::{Kabkota, KodeWilayah, RepositoriWilayah, Wilayah};
use super::use_cases::BarisWilayah;

/// Data Kepmendagri No. 300.2.2-2430 Tahun 2025 (web/database/data/README.md), ikut di dalam
/// binary agar seeder tidak bergantung pada letak berkas di server.
pub const DATA_KEPMENDAGRI_2025: &str =
    include_str!("../../../database/data/wilayah-kepmendagri-2025.csv");

/// Batas parameter PostgreSQL 65.535; 1.000 baris × 6 kolom aman di bawahnya.
const UKURAN_KELOMPOK: usize = 1_000;

pub struct RepositoriWilayahDatabase;

impl RepositoriWilayah for RepositoriWilayahDatabase {
    async fn simpan_semua(&self, wilayah: &[Wilayah]) -> Result<(), GalatPenyimpanan> {
        let waktu = laravel::now().timestamp();
        let baris: Vec<BarisTabel> = wilayah
            .iter()
            .map(|satu| BarisTabel::dari(satu, waktu))
            .collect();
        db::transaction(async |_| {
            for kelompok in baris.chunks(UKURAN_KELOMPOK) {
                sisipkan(kelompok).await?;
            }
            Ok(())
        })
        .await
        .map_err(GalatPenyimpanan::dari)
    }

    async fn temukan(&self, kode: &KodeWilayah) -> Result<Option<Wilayah>, GalatPenyimpanan> {
        let nilai = kode.nilai();
        let nama = db::query!("SELECT nama FROM wilayah WHERE kode = {nilai}")
            .scalar::<String>()
            .await
            .map_err(GalatPenyimpanan::dari)?;
        Ok(nama.map(|nama| Wilayah {
            kode: kode.clone(),
            nama,
        }))
    }

    async fn daftar_anak(
        &self,
        induk: Option<&KodeWilayah>,
    ) -> Result<Vec<Wilayah>, GalatPenyimpanan> {
        // Dua query terpisah agar keduanya memakai indeks kode_induk (IS NULL juga terindeks).
        let baris = match induk.map(KodeWilayah::nilai) {
            None => {
                db::query!("SELECT kode, nama FROM wilayah WHERE kode_induk IS NULL ORDER BY nama")
            }
            Some(induk) => db::query!(
                "SELECT kode, nama FROM wilayah WHERE kode_induk = {induk} ORDER BY nama"
            ),
        };
        let baris = baris.select().await.map_err(GalatPenyimpanan::dari)?;
        baris.iter().map(baca_wilayah).collect()
    }

    async fn daftar_kabkota(&self) -> Result<Vec<Kabkota>, GalatPenyimpanan> {
        let baris = db::query!(
            "SELECT k.kode, k.nama, p.nama AS nama_provinsi
             FROM wilayah k JOIN wilayah p ON p.kode = k.kode_induk
             WHERE k.tingkat = 'kabkota' ORDER BY p.nama, k.nama"
        )
        .select()
        .await
        .map_err(GalatPenyimpanan::dari)?;
        baris.iter().map(baca_kabkota).collect()
    }
}

fn baca_wilayah(baris: &db::AnyRow) -> Result<Wilayah, GalatPenyimpanan> {
    let kode: String = baris.try_get("kode").map_err(GalatPenyimpanan::dari)?;
    Ok(Wilayah {
        kode: KodeWilayah::dari(&kode).map_err(GalatPenyimpanan::dari)?,
        nama: baris.try_get("nama").map_err(GalatPenyimpanan::dari)?,
    })
}

fn baca_kabkota(baris: &db::AnyRow) -> Result<Kabkota, GalatPenyimpanan> {
    let kode: String = baris.try_get("kode").map_err(GalatPenyimpanan::dari)?;
    Ok(Kabkota {
        kode: KodeWilayah::dari(&kode).map_err(GalatPenyimpanan::dari)?,
        nama: baris.try_get("nama").map_err(GalatPenyimpanan::dari)?,
        nama_provinsi: baris
            .try_get("nama_provinsi")
            .map_err(GalatPenyimpanan::dari)?,
    })
}

struct BarisTabel {
    kode: String,
    nama: String,
    tingkat: &'static str,
    kode_induk: Option<String>,
    created_at: Timestamp,
    updated_at: Timestamp,
}

impl BarisTabel {
    fn dari(wilayah: &Wilayah, waktu: Timestamp) -> Self {
        Self {
            kode: wilayah.kode.nilai().to_owned(),
            nama: wilayah.nama.clone(),
            tingkat: wilayah.kode.tingkat().nama(),
            kode_induk: wilayah.kode.induk().map(|induk| induk.nilai().to_owned()),
            created_at: waktu,
            updated_at: waktu,
        }
    }
}

async fn sisipkan(kelompok: &[BarisTabel]) -> laravel::Result<()> {
    db::query!(
        "INSERT INTO wilayah (kode, nama, tingkat, kode_induk, created_at, updated_at)
         VALUES {...kelompok(kode, nama, tingkat, kode_induk, created_at, updated_at)}
         ON CONFLICT (kode) DO UPDATE SET nama = excluded.nama, updated_at = excluded.updated_at"
    )
    .insert()
    .await?;
    Ok(())
}

/// Membaca CSV `kode,nama` dengan baris judul; nama boleh diapit tanda kutip
/// (`"Lubuk Pakam I,II"`).
pub fn baca_csv(isi: &str) -> impl Iterator<Item = BarisWilayah> + '_ {
    isi.lines().skip(1).filter_map(|baris| {
        let (kode, nama) = baris.split_once(',')?;
        Some(BarisWilayah {
            kode: kode.to_owned(),
            nama: buka_kutip(nama),
        })
    })
}

fn buka_kutip(nama: &str) -> String {
    match nama.strip_prefix('"').and_then(|isi| isi.strip_suffix('"')) {
        Some(isi) => isi.replace("\"\"", "\""),
        None => nama.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn baris(kode: &str, nama: &str) -> BarisWilayah {
        BarisWilayah {
            kode: kode.to_owned(),
            nama: nama.to_owned(),
        }
    }

    #[test]
    fn wil_01_membaca_csv_termasuk_nama_berkoma_dan_berkutip() {
        let isi = concat!(
            "kode,nama\n35,Jawa Timur\n",
            "1207281007,\"Lubuk Pakam I,II\"\n",
            "11,\"Aceh \"\"Darussalam\"\"\"\n",
        );

        let hasil: Vec<_> = baca_csv(isi).collect();

        assert_eq!(
            hasil,
            [
                baris("35", "Jawa Timur"),
                baris("1207281007", "Lubuk Pakam I,II"),
                baris("11", "Aceh \"Darussalam\""),
            ]
        );
    }
}
