use super::*;
use crate::bersama::Tanggal;
use crate::features::santri::domain::{JenisKelamin, SaringanDaftar};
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
        sebelumnya: None,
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
    async fn profil_di_luar_cakupan_tidak_ada() {
        let repositori = repositori();
        let lihat = LihatProfilSantri::new(&repositori);
        let dpd = CakupanWilayah::Kabkota(kode("3507"));

        assert!(lihat.jalankan("santri-0001", &dpd).await.unwrap().is_some());
        assert!(lihat.jalankan("santri-0002", &dpd).await.unwrap().is_none());
    }
}

mod san_06_daftar_santri {
    use super::*;

    fn halaman_pertama(saringan: SaringanDaftar) -> FilterDaftar {
        FilterDaftar {
            saringan,
            halaman: 1,
        }
    }

    async fn id_daftar(
        repositori: &RepositoriSantriMemori,
        filter: FilterDaftar,
        cakupan: &CakupanWilayah,
    ) -> Vec<String> {
        let halaman = DaftarSantri::new(repositori)
            .jalankan(&filter, cakupan)
            .await
            .unwrap();
        halaman.santri.into_iter().map(|b| b.santri.id).collect()
    }

    #[tokio::test]
    async fn dpd_hanya_melihat_santri_di_kabkotanya() {
        let repositori = repositori();
        let dpd = CakupanWilayah::Kabkota(kode("3507"));

        let id = id_daftar(&repositori, halaman_pertama(SaringanDaftar::Semua), &dpd).await;

        assert_eq!(id, ["santri-0001"]);
    }

    #[tokio::test]
    async fn filter_belum_diisi_melewatkan_santri_yang_sudah_diisi() {
        let repositori = repositori();
        let mut sudah = santri("santri-0003", "Ahmad Sudah", "3507");
        sudah.sebelumnya = Some(0);
        repositori.tambahkan(sudah);

        let semua = id_daftar(
            &repositori,
            halaman_pertama(SaringanDaftar::Semua),
            &CakupanWilayah::Semua,
        );
        let belum = id_daftar(
            &repositori,
            halaman_pertama(SaringanDaftar::KedatanganBelumDiisi),
            &CakupanWilayah::Semua,
        );

        assert_eq!(semua.await.len(), 3);
        assert_eq!(belum.await, ["santri-0001", "santri-0002"]);
    }

    #[tokio::test]
    async fn d_68_filter_belum_lengkap_memuat_santri_tanpa_foto_walau_kedatangan_diisi() {
        let repositori = RepositoriSantriMemori::default();
        let mut lengkap = santri("santri-0001", "Ahmad Lengkap", "3507");
        lengkap.sebelumnya = Some(2);
        let mut tanpa_foto = santri("santri-0002", "Ahmad Tanpa Foto", "3507");
        tanpa_foto.sebelumnya = Some(2);
        tanpa_foto.foto_path = String::new();
        repositori.tambahkan(lengkap);
        repositori.tambahkan(tanpa_foto);

        let filter = halaman_pertama(SaringanDaftar::BelumLengkap);
        let id = id_daftar(&repositori, filter, &CakupanWilayah::Semua).await;

        assert_eq!(id, ["santri-0002"]);
    }
}
