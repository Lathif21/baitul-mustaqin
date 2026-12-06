use super::*;
use crate::features::santri::domain::URUTAN_TERAKHIR;
use crate::features::santri::memori::UrutanNomorMemori;

fn tanggal(hari: u8) -> TanggalDaftar {
    TanggalDaftar::dari(2026, 12, hari).unwrap()
}

fn kode(nilai: &str) -> KodeWilayah {
    KodeWilayah::dari(nilai).unwrap()
}

async fn nomor(urutan: &UrutanNomorMemori, hari: u8, kode_dpd: &str) -> String {
    let (tanggal, kode_dpd) = (tanggal(hari), kode(kode_dpd));
    let nomor = BuatNomorSantri::new(urutan)
        .jalankan(&tanggal, &kode_dpd)
        .await;
    nomor.unwrap().nilai().to_owned()
}

mod san_02_buat_nomor_santri {
    use super::*;

    #[tokio::test]
    async fn urutan_berlanjut_per_tanggal_per_dpd() {
        let urutan = UrutanNomorMemori::default();

        assert_eq!(nomor(&urutan, 6, "3507").await, "2612063507001");
        assert_eq!(nomor(&urutan, 6, "3507").await, "2612063507002");
        assert_eq!(nomor(&urutan, 6, "3573").await, "2612063573001");
        assert_eq!(nomor(&urutan, 7, "3507").await, "2612073507001");
    }

    #[tokio::test]
    async fn kode_yang_bukan_kabkota_tidak_memakai_urutan() {
        let urutan = UrutanNomorMemori::default();

        let hasil = BuatNomorSantri::new(&urutan)
            .jalankan(&tanggal(6), &kode("35"))
            .await;

        assert_eq!(hasil.unwrap_err().kode(), "bukan_kabkota");
        assert_eq!(nomor(&urutan, 6, "3507").await, "2612063507001");
    }

    #[tokio::test]
    async fn menolak_setelah_urutan_999_terpakai() {
        let urutan =
            UrutanNomorMemori::dengan_terakhir(&tanggal(6), &kode("3507"), URUTAN_TERAKHIR);

        let hasil = BuatNomorSantri::new(&urutan)
            .jalankan(&tanggal(6), &kode("3507"))
            .await;

        assert_eq!(hasil.unwrap_err().kode(), "urutan_nomor_habis");
    }
}
