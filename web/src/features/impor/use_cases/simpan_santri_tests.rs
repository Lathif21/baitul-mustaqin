use super::*;
use crate::features::dpd::memori::RepositoriDpdMemori;
use crate::features::impor::domain::{BarisLama, normalkan};
use crate::features::impor::memori_simpan::SimpanImporMemori;
use crate::features::santri::domain::{KunciSantriLama, SantriLamaBaru};
use crate::features::santri::memori::UrutanNomorMemori;
use crate::features::santri::memori_kunci_dihapus::KunciDihapusMemori;
use crate::features::santri::memori_santri_lama::SantriLamaMemori;
use crate::features::wilayah::domain::{RepositoriWilayah, Wilayah};
use crate::features::wilayah::memori::RepositoriWilayahMemori;

const NIK_COCOK: &str = "3507011203990001";

fn tanggal(tahun: i32, bulan: u8, hari: u8) -> Tanggal {
    Tanggal::dari(tahun, bulan, hari).unwrap()
}

fn hari_ini() -> Tanggal {
    tanggal(2026, 12, 12)
}

/// Putra lahir 12-03-1999, masuk 05-01-2020, Kabupaten Malang, dengan NIK yang cocok.
fn lama() -> BarisLama {
    BarisLama {
        nama: "Budi Karangan".to_owned(),
        jenis_kelamin: Some("L".to_owned()),
        tanggal_lahir: Some("12-03-1999".to_owned()),
        tanggal_masuk: Some(tanggal(2020, 1, 5)),
        jumlah_kedatangan: Some(4),
        nomor_identitas: Some(NIK_COCOK.to_owned()),
        ..BarisLama::default()
    }
}

fn siap(lama: BarisLama, kabkota: Option<&str>) -> BarisSiap {
    BarisSiap {
        id: "baris-1".to_owned(),
        normal: normalkan(lama, hari_ini()).unwrap(),
        kode_kabkota: kabkota.map(|kode| KodeWilayah::dari(kode).unwrap()),
    }
}

async fn wilayah_uji() -> RepositoriWilayahMemori {
    let wilayah = RepositoriWilayahMemori::default();
    let kecamatan = Wilayah {
        kode: KodeWilayah::dari("350701").unwrap(),
        nama: "Kecamatan Karangan".to_owned(),
    };
    (&wilayah).simpan_semua(&[kecamatan]).await.unwrap();
    wilayah
}

struct Hasil {
    catatan: Vec<BarisDisimpan>,
    santri: Vec<SantriLamaBaru>,
}

async fn simpan_dengan(baris: BarisSiap, santri: &SantriLamaMemori) -> Hasil {
    simpan_lengkap(baris, santri, &KunciDihapusMemori::default()).await
}

/// Dengan kunci santri yang datanya sudah dihapus (D-103).
async fn simpan_lengkap(
    baris: BarisSiap,
    santri: &SantriLamaMemori,
    kunci: &KunciDihapusMemori,
) -> Hasil {
    let (wilayah, urutan) = (wilayah_uji().await, UrutanNomorMemori::default());
    let (dpd, impor) = (RepositoriDpdMemori::default(), SimpanImporMemori::default());
    let simpan = SimpanBarisLama::new(PortSimpanBaris {
        wilayah: &wilayah,
        nomor: BuatNomorSantri::new(&urutan),
        dpd: &dpd,
        santri,
        impor: &impor,
        kunci,
    });
    simpan.jalankan(&baris, hari_ini()).await.unwrap();
    Hasil {
        catatan: impor.catatan(),
        santri: santri.semua(),
    }
}

async fn simpan(baris: BarisSiap) -> Hasil {
    simpan_dengan(baris, &SantriLamaMemori::default()).await
}

fn alasan(hasil: &Hasil) -> Vec<&'static str> {
    match &hasil.catatan[0].hasil {
        HasilSimpan::PerluCek { alasan, .. } => alasan.iter().map(KodeKesalahan::kode).collect(),
        HasilSimpan::Baru { .. } | HasilSimpan::Diperbarui { .. } => Vec::new(),
        HasilSimpan::Gagal(alasan) => vec![alasan.kode()],
    }
}

mod imp_04_nomor_santri_data_lama {
    use super::*;

    #[tokio::test]
    async fn nomor_dari_tanggal_masuk_dan_kab_kota_hasil_pencocokan() {
        let hasil = simpan(siap(lama(), Some("3507"))).await;

        let nomor = hasil.santri[0].nomor.clone().unwrap();
        assert_eq!(nomor.nilai(), "2001053507001");
        assert!(matches!(hasil.catatan[0].hasil, HasilSimpan::Baru { .. }));
    }

    #[tokio::test]
    async fn tanpa_tanggal_masuk_santri_dibuat_tanpa_nomor_dan_perlu_dicek() {
        let baris = BarisLama {
            tanggal_masuk: None,
            ..lama()
        };

        let hasil = simpan(siap(baris, Some("3507"))).await;

        assert!(hasil.santri[0].nomor.is_none());
        assert_eq!(alasan(&hasil), ["tanpa_nomor_santri"]);
    }

    #[tokio::test]
    async fn tanpa_kab_kota_baris_gagal_tanpa_santri() {
        let hasil = simpan(siap(lama(), None)).await;

        assert!(hasil.santri.is_empty());
        assert_eq!(alasan(&hasil), ["kabkota_kosong"]);
    }
}

mod imp_05_kedatangan_data_lama {
    use super::*;

    #[tokio::test]
    async fn jumlah_di_atas_batas_disimpan_dan_ditandai() {
        let baris = BarisLama {
            jumlah_kedatangan: Some(200),
            ..lama()
        };

        let hasil = simpan(siap(baris, Some("3507"))).await;

        assert_eq!(hasil.santri[0].jumlah_kedatangan_sebelumnya, Some(200));
        assert!(hasil.santri[0].perlu_cek_kedatangan);
        assert_eq!(alasan(&hasil), ["kedatangan_di_atas_batas"]);
    }
}

mod imp_06_nik_dan_identitas_lama {
    use super::*;

    #[tokio::test]
    async fn nik_yang_lolos_nik_01_disimpan_sebagai_nik() {
        let hasil = simpan(siap(lama(), Some("3507"))).await;

        let nik = hasil.santri[0]
            .nik
            .as_ref()
            .map(|nik| nik.nilai().to_owned());
        assert_eq!(nik.as_deref(), Some(NIK_COCOK));
    }

    #[tokio::test]
    async fn kecamatan_yang_tidak_ada_menjadi_identitas_lama() {
        let baris = BarisLama {
            nomor_identitas: Some("9999011203990001".to_owned()),
            ..lama()
        };

        let hasil = simpan(siap(baris, Some("3507"))).await;

        assert!(hasil.santri[0].nik.is_none());
        assert!(hasil.santri[0].identitas_lama.is_some());
        assert_eq!(alasan(&hasil), ["nik_perlu_dilengkapi"]);
    }

    #[tokio::test]
    async fn nik_yang_sudah_dipakai_santri_lain_menjadi_identitas_lama() {
        let santri = SantriLamaMemori::dengan_nik_terpakai(NIK_COCOK);

        let hasil = simpan_dengan(siap(lama(), Some("3507")), &santri).await;

        assert!(hasil.santri[0].nik.is_none());
        assert!(hasil.santri[0].identitas_lama.is_some());
        assert_eq!(alasan(&hasil), ["nik_perlu_dilengkapi"]);
    }
}

mod imp_07_impor_ulang {
    use super::*;

    /// Santri dari impor pertama: belum bernomor, tempat lahir "Malang", jumlah kedatangan 2.
    async fn santri_impor_pertama() -> SantriLamaMemori {
        let pertama = SantriLamaMemori::default();
        let baris = BarisLama {
            nomor_lama: Some("17".to_owned()),
            tempat_lahir: Some("Malang".to_owned()),
            tanggal_masuk: None,
            jumlah_kedatangan: Some(2),
            ..lama()
        };
        simpan_dengan(siap(baris, Some("3507")), &pertama).await;
        pertama
    }

    fn baris_ulang() -> BarisSiap {
        let baris = BarisLama {
            nomor_lama: Some(" 17".to_owned()),
            nama: "BUDI  karangan".to_owned(),
            tempat_lahir: Some("Blitar".to_owned()),
            ..lama()
        };
        siap(baris, Some("3507"))
    }

    #[tokio::test]
    async fn baris_yang_sama_tidak_membuat_santri_ganda() {
        let santri = santri_impor_pertama().await;

        let hasil = simpan_dengan(baris_ulang(), &santri).await;

        assert_eq!(hasil.santri.len(), 1);
        let harapan = HasilSimpan::Diperbarui {
            santri_id: "santri-1".to_owned(),
        };
        assert_eq!(hasil.catatan[0].hasil, harapan);
    }

    #[tokio::test]
    async fn isian_kosong_dilengkapi_tanpa_menimpa_yang_sudah_ada() {
        let santri = santri_impor_pertama().await;

        let hasil = simpan_dengan(baris_ulang(), &santri).await;

        let santri = &hasil.santri[0];
        assert_eq!(santri.tempat_lahir.as_deref(), Some("Malang"));
        assert_eq!(santri.jumlah_kedatangan_sebelumnya, Some(2));
        assert_eq!(santri.tanggal_masuk_pertama, Some(tanggal(2020, 1, 5)));
        let nomor = santri.nomor.as_ref().map(|nomor| nomor.nilai().to_owned());
        assert_eq!(nomor.as_deref(), Some("2001053507001"));
    }
}

mod d_103_impor_ulang_santri_dihapus {
    use super::*;

    /// Kunci baris `lama()` yang tersimpan saat datanya dihapus: tanpa nomor lama.
    fn kunci_dihapus() -> KunciDihapusMemori {
        let lahir = Some(tanggal(1999, 3, 12));
        KunciDihapusMemori::dengan(&KunciSantriLama::dari(None, "budi karangan", lahir))
    }

    #[tokio::test]
    async fn baris_santri_yang_datanya_dihapus_gagal_tanpa_santri() {
        let santri = SantriLamaMemori::default();

        let hasil = simpan_lengkap(siap(lama(), Some("3507")), &santri, &kunci_dihapus()).await;

        assert!(hasil.santri.is_empty());
        assert_eq!(alasan(&hasil), ["data_pribadi_dihapus"]);
    }

    #[tokio::test]
    async fn santri_lain_tetap_dibuat() {
        let baris = BarisLama {
            nama: "Budi Lain".to_owned(),
            ..lama()
        };

        let hasil = simpan_lengkap(
            siap(baris, Some("3507")),
            &SantriLamaMemori::default(),
            &kunci_dihapus(),
        )
        .await;

        assert_eq!(hasil.santri.len(), 1);
    }
}
