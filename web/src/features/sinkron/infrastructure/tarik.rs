//! Tarik data per tabel. Setiap query memilih kolomnya sendiri lewat `json_build_object`, jadi
//! kolom pribadi yang tidak tercantum (NIK, alamat, kontak, foto) tidak pernah terkirim (PRIV-03).
//! Semua query memakai urutan `(updated_at, id)` dan cursor yang sama.

use std::time::SystemTime;

use laravel::db::AnyRow;
use laravel::time::Timestamp;

use crate::bersama::GalatPenyimpanan;
use crate::features::sinkron::domain::{
    BarisTarik, Cursor, PermintaanTarik, SantriTunggal, SumberTarik, TabelTarik,
};
use crate::waktu::ke_timestamp;

use super::{santri_tunggal, tarik_master, tarik_santri};

pub struct SumberTarikDatabase;

/// Nilai query yang sama untuk semua tabel.
pub(super) struct Batas {
    pub mikro: Option<i64>,
    pub id: Option<String>,
    pub sebelum: Timestamp,
    pub batas: i64,
}

impl Batas {
    fn dari(permintaan: &PermintaanTarik) -> laravel::Result<Self> {
        Ok(Self {
            mikro: permintaan.cursor.as_ref().map(Cursor::mikrodetik),
            id: permintaan
                .cursor
                .as_ref()
                .map(|cursor| cursor.id().to_owned()),
            sebelum: ke_timestamp(permintaan.sebelum)?,
            batas: i64::from(permintaan.batas),
        })
    }
}

impl SumberTarik for SumberTarikDatabase {
    async fn halaman(
        &self,
        permintaan: &PermintaanTarik,
    ) -> Result<Vec<BarisTarik>, GalatPenyimpanan> {
        let hasil = async {
            let batas = Batas::dari(permintaan)?;
            let baris = baris_tabel(permintaan.tabel, &batas).await?;
            baris
                .iter()
                .map(baca_baris)
                .collect::<laravel::Result<Vec<_>>>()
        };
        hasil.await.map_err(GalatPenyimpanan::dari)
    }

    async fn santri(&self, id: &str) -> Result<Option<SantriTunggal>, GalatPenyimpanan> {
        let hasil = santri_tunggal::santri_tunggal(id, laravel::now().timestamp()).await;
        hasil.map_err(GalatPenyimpanan::dari)
    }

    async fn foto_santri(
        &self,
        id: &str,
        sekarang: SystemTime,
    ) -> Result<Option<String>, GalatPenyimpanan> {
        let hasil = async { santri_tunggal::foto(id, ke_timestamp(sekarang)?).await };
        hasil.await.map_err(GalatPenyimpanan::dari)
    }
}

async fn baris_tabel(tabel: TabelTarik, batas: &Batas) -> laravel::Result<Vec<AnyRow>> {
    match tabel {
        TabelTarik::Santri => tarik_santri::santri(batas).await,
        TabelTarik::Izin => tarik_santri::izin(batas).await,
        TabelTarik::Kedatangan => tarik_santri::kedatangan(batas).await,
        TabelTarik::Penitipan => tarik_santri::penitipan(batas).await,
        TabelTarik::Kamar => tarik_master::kamar(batas).await,
        TabelTarik::Loker => tarik_master::loker(batas).await,
        TabelTarik::JenisBarang => tarik_master::jenis_barang(batas).await,
        TabelTarik::JenisBarangAlias => tarik_master::jenis_barang_alias(batas).await,
    }
}

/// Kolom `data` (objek JSON), `mikro` (`updated_at` dalam mikrodetik), dan `id`.
fn baca_baris(baris: &AnyRow) -> laravel::Result<BarisTarik> {
    let id: String = baris.try_get("id")?;
    Ok(BarisTarik {
        json: baris.try_get("data")?,
        cursor: Cursor::baru(baris.try_get("mikro")?, &id),
    })
}
