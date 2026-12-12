use std::time::{Duration, UNIX_EPOCH};

use super::*;
use crate::bersama::Tanggal;
use crate::features::impor::domain::{
    AlasanGagal, HasilBaris, LembarTidakTerbaca, Sel, StatusBatch,
};
use crate::features::impor::memori::{
    AntreanMemori, FileImporMemori, LembarMemori, RepositoriImporMemori,
};
use crate::features::log::domain::{Aksi, Entitas, KonteksAksi};
use crate::features::log::memori::PencatatMemori;

fn konteks(pengguna: Option<&str>) -> KonteksAksi {
    let waktu = UNIX_EPOCH + Duration::from_secs(1_796_526_000);
    KonteksAksi::web(waktu, pengguna.map(str::to_owned))
}

fn hari_ini() -> Tanggal {
    Tanggal::dari(2026, 12, 12).unwrap()
}

fn teks(isi: &str) -> Sel {
    Sel::Teks(isi.to_owned())
}

/// Tiga baris: satu terbaca, satu kosong (dilewati), satu tanpa nama.
fn lembar_uji() -> Vec<Vec<Sel>> {
    vec![
        vec![teks("A-1"), teks("Ahmad Karangan"), teks("L")],
        vec![Sel::Kosong],
        vec![teks("A-2"), Sel::Kosong, teks("P")],
    ]
}

struct Uji {
    file: FileImporMemori,
    impor: RepositoriImporMemori,
    log: PencatatMemori,
    antrean: AntreanMemori,
    lembar: LembarMemori,
}

impl Uji {
    fn baru(lembar: Result<Vec<Vec<Sel>>, LembarTidakTerbaca>) -> Self {
        Self {
            file: FileImporMemori::default(),
            impor: RepositoriImporMemori::default(),
            log: PencatatMemori::default(),
            antrean: AntreanMemori::default(),
            lembar: LembarMemori(lembar),
        }
    }

    async fn mulai(&self, pengguna: Option<&str>) -> Result<String, GagalImpor> {
        let unggahan = FileUnggahan {
            nama_file: "data-lama.xls".to_owned(),
            isi: vec![1, 2, 3],
        };
        let port = PortMulaiImpor {
            file: &self.file,
            impor: &self.impor,
            log: &self.log,
            antrean: &self.antrean,
        };
        MulaiImpor::new(port)
            .jalankan(&unggahan, &konteks(pengguna))
            .await
    }

    async fn baca(&self, batch_id: &str) -> Result<(), GagalImpor> {
        BacaFileImpor::new(&self.file, &self.impor, &self.lembar)
            .jalankan(batch_id, hari_ini())
            .await
    }
}

mod imp_01_mulai_impor {
    use super::*;

    #[tokio::test]
    async fn file_disimpan_batch_dibuat_dan_job_dikirim() {
        let uji = Uji::baru(Ok(lembar_uji()));
        let id = uji.mulai(Some("admin-1")).await.unwrap();
        let batch = uji.impor.tersimpan(&id).unwrap();
        assert_eq!(batch.batch.status, StatusBatch::Diproses);
        assert_eq!(batch.baru.oleh, "admin-1");
        assert!(uji.file.ada(&batch.baru.file_path));
        assert_eq!(*uji.antrean.terkirim.lock().unwrap(), [id]);
    }

    #[tokio::test]
    async fn dicatat_di_log_dengan_id_batch_saja() {
        let uji = Uji::baru(Ok(lembar_uji()));
        let id = uji.mulai(Some("admin-1")).await.unwrap();
        let entri = uji.log.semua();
        assert_eq!(entri.len(), 1);
        assert_eq!(entri[0].aksi, Aksi::ImporDimulai);
        assert_eq!(entri[0].entitas, Some(Entitas::impor_batch(&id)));
    }

    #[tokio::test]
    async fn tanpa_pengguna_ditolak_dan_file_tidak_tertinggal() {
        let uji = Uji::baru(Ok(lembar_uji()));
        let galat = uji.mulai(None).await.unwrap_err();
        assert!(matches!(galat, GagalImpor::TanpaPengguna));
        assert_eq!(uji.file.jumlah(), 0);
    }
}

mod imp_01_baca_file {
    use super::*;

    #[tokio::test]
    async fn baris_terbaca_dan_gagal_disimpan_dengan_nomornya() {
        let uji = Uji::baru(Ok(lembar_uji()));
        let id = uji.mulai(Some("admin-1")).await.unwrap();
        uji.baca(&id).await.unwrap();
        let batch = uji.impor.tersimpan(&id).unwrap();
        let nomor: Vec<u32> = batch.baris.iter().map(|b| b.nomor_baris).collect();
        assert_eq!(nomor, [1, 3]);
        assert!(matches!(batch.baris[0].hasil, HasilBaris::Terbaca(_)));
        assert_eq!(
            batch.baris[1].hasil,
            HasilBaris::Gagal(AlasanGagal::TanpaNama)
        );
        assert_eq!((batch.jumlah_baris, batch.baris_dibaca), (Some(3), 2));
    }

    #[tokio::test]
    async fn file_dihapus_setelah_dibaca() {
        let uji = Uji::baru(Ok(lembar_uji()));
        let id = uji.mulai(Some("admin-1")).await.unwrap();
        uji.baca(&id).await.unwrap();
        let batch = uji.impor.tersimpan(&id).unwrap();
        assert_eq!(batch.batch.file_path, None);
        assert!(!uji.file.ada(&batch.baru.file_path));
    }

    #[tokio::test]
    async fn dijalankan_ulang_tidak_menggandakan_baris() {
        let uji = Uji::baru(Ok(lembar_uji()));
        let id = uji.mulai(Some("admin-1")).await.unwrap();
        let path = uji.impor.tersimpan(&id).unwrap().baru.file_path;
        uji.baca(&id).await.unwrap();
        (&uji.file).simpan(&[1, 2, 3]).await.unwrap();
        uji.impor.pulihkan_file(&id, &path);
        uji.baca(&id).await.unwrap();
        assert_eq!(uji.impor.tersimpan(&id).unwrap().baris.len(), 2);
    }

    #[tokio::test]
    async fn batch_yang_filenya_sudah_dibaca_tidak_dibaca_lagi() {
        let uji = Uji::baru(Ok(lembar_uji()));
        let id = uji.mulai(Some("admin-1")).await.unwrap();
        uji.baca(&id).await.unwrap();
        uji.baca(&id).await.unwrap();
        assert_eq!(uji.impor.tersimpan(&id).unwrap().baris.len(), 2);
    }

    #[tokio::test]
    async fn file_yang_tidak_terbaca_menggagalkan_batch() {
        let uji = Uji::baru(Err(LembarTidakTerbaca::BukanLembarKerja));
        let id = uji.mulai(Some("admin-1")).await.unwrap();
        uji.baca(&id).await.unwrap();
        let batch = uji.impor.tersimpan(&id).unwrap();
        assert_eq!(batch.batch.status, StatusBatch::Gagal);
        assert_eq!(batch.alasan_gagal, Some("file_tidak_terbaca"));
        assert_eq!(uji.file.jumlah(), 0);
    }

    #[tokio::test]
    async fn batch_yang_tidak_ada_ditolak() {
        let uji = Uji::baru(Ok(lembar_uji()));
        let galat = uji.baca("batch-lain").await.unwrap_err();
        assert!(matches!(galat, GagalImpor::BatchTidakDitemukan));
    }
}

mod imp_02_normalisasi_saat_dibaca {
    use super::*;
    use crate::features::impor::domain::TanggalLahirLama;
    use crate::features::santri::domain::JenisKelamin;

    /// Baris 1 perempuan dengan tanggal lahir hanya tahun; baris 2 jenis kelamin tidak dikenal.
    fn lembar() -> Vec<Vec<Sel>> {
        let baris = |jenis_kelamin: &str, lahir: &str| {
            let sel = [
                "A-1",
                "Siti Karangan",
                jenis_kelamin,
                "Malang",
                lahir,
                "KAB. MALANG",
            ];
            sel.map(teks).to_vec()
        };
        vec![baris("Perempuan", "1999"), baris("?", "12-03-1999")]
    }

    #[tokio::test]
    async fn baris_terbaca_disimpan_dengan_hasil_normalisasi() {
        let uji = Uji::baru(Ok(lembar()));
        let id = uji.mulai(Some("admin-1")).await.unwrap();
        uji.baca(&id).await.unwrap();
        let batch = uji.impor.tersimpan(&id).unwrap();
        let HasilBaris::Terbaca(normal) = &batch.baris[0].hasil else {
            panic!("baris 1 harus terbaca");
        };
        assert_eq!(normal.jenis_kelamin, JenisKelamin::P);
        assert_eq!(normal.tanggal_lahir, TanggalLahirLama::HanyaTahun(1999));
        assert_eq!(
            batch.baris[1].hasil,
            HasilBaris::Gagal(AlasanGagal::JenisKelaminTidakDikenal)
        );
    }
}
