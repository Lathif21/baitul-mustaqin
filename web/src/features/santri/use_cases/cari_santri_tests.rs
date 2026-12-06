use super::*;
use crate::bersama::Tanggal;
use crate::features::santri::domain::JenisKelamin;
use crate::features::santri::memori::{RepositoriSantriMemori, SantriTersimpan};
use crate::features::wilayah::domain::KodeWilayah;

fn kode(nilai: &str) -> KodeWilayah {
    KodeWilayah::dari(nilai).unwrap()
}

fn lahir() -> Tanggal {
    Tanggal::dari(1999, 3, 12).unwrap()
}

fn santri(id: &str, nama: &str, kabkota: &str) -> SantriTersimpan {
    SantriTersimpan {
        id: id.to_owned(),
        nomor: format!("261206{kabkota}001"),
        nik: format!("350701120399{}", &id[id.len() - 4..]),
        dpd_pendaftar_id: None,
        foto_path: "foto-santri/1.jpg".to_owned(),
        persetujuan_oleh: "admin-1".to_owned(),
        kode_kabkota: kode(kabkota),
        berlaku_sejak: lahir(),
        nama: nama.to_owned(),
        jenis_kelamin: JenisKelamin::L,
        tanggal_lahir: lahir(),
    }
}

fn repositori() -> RepositoriSantriMemori {
    let repositori = RepositoriSantriMemori::default();
    repositori.tambahkan(santri("santri-0001", "Ahmad Sintetis", "3507"));
    repositori.tambahkan(santri("santri-0002", "Ahmad Kota", "3573"));
    repositori
}

fn nama(kata: &str) -> KataKunciSantri {
    KataKunciSantri::dari(kata, Some(lahir())).unwrap()
}

async fn id_hasil(repositori: &RepositoriSantriMemori, cakupan: &CakupanWilayah) -> Vec<String> {
    let hasil = CariSantri::new(repositori)
        .jalankan(&nama("AHMAD"), cakupan)
        .await
        .unwrap();
    hasil.santri.into_iter().map(|s| s.id).collect()
}

mod san_03_cari_santri {
    use super::*;

    #[tokio::test]
    async fn admin_menemukan_santri_di_semua_wilayah() {
        let repositori = repositori();

        let id = id_hasil(&repositori, &CakupanWilayah::Semua).await;

        assert_eq!(id, ["santri-0001", "santri-0002"]);
    }

    #[tokio::test]
    async fn dpd_hanya_menemukan_santri_di_kabkotanya() {
        let repositori = repositori();

        let id = id_hasil(&repositori, &CakupanWilayah::Kabkota(kode("3507"))).await;

        assert_eq!(id, ["santri-0001"]);
    }

    #[tokio::test]
    async fn ringkasan_di_luar_cakupan_tidak_ada() {
        let repositori = repositori();
        let lihat = LihatRingkasanSantri::new(&repositori);
        let dpd = CakupanWilayah::Kabkota(kode("3507"));

        assert!(lihat.jalankan("santri-0001", &dpd).await.unwrap().is_some());
        assert!(lihat.jalankan("santri-0002", &dpd).await.unwrap().is_none());
    }
}
