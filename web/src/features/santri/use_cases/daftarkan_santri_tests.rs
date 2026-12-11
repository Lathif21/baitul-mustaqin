use std::time::{Duration, SystemTime, UNIX_EPOCH};

use super::*;
use crate::features::dpd::memori::RepositoriDpdMemori;
use crate::features::log::memori::PencatatMemori;
use crate::features::nik::domain::PemilikNik;
use crate::features::nik::memori::PemilikNikMemori;
use crate::features::santri::domain::{IsianDomisili, JenisKelamin};
use crate::features::santri::memori::{
    PenyimpanFotoMemori, RepositoriSantriMemori, UrutanNomorMemori,
};
use crate::features::wilayah::domain::Wilayah;
use crate::features::wilayah::memori::RepositoriWilayahMemori;

/// 6 Desember 2026 pukul 10.00 WIB.
fn waktu() -> SystemTime {
    UNIX_EPOCH + Duration::from_secs(1_796_526_000)
}

fn kode(nilai: &str) -> KodeWilayah {
    KodeWilayah::dari(nilai).unwrap()
}

/// Header PNG 300 × 400 px: cukup untuk pemeriksaan ukuran foto.
fn foto_3_4() -> Vec<u8> {
    let mut isi = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 0, 0, 0, 13];
    isi.extend_from_slice(b"IHDR");
    isi.extend_from_slice(&300_u32.to_be_bytes());
    isi.extend_from_slice(&400_u32.to_be_bytes());
    isi
}

fn data() -> DataSantriBaru {
    DataSantriBaru {
        nama: "Ahmad Sintetis".to_owned(),
        jenis_kelamin: JenisKelamin::L,
        tempat_lahir: "Malang".to_owned(),
        tanggal_lahir: Tanggal::dari(1999, 3, 12).unwrap(),
        nik: "3507011203990001".to_owned(),
        no_hp: "081234567890".to_owned(),
        email: None,
        pekerjaan: None,
        jumlah_kedatangan_sebelumnya: None,
        domisili: IsianDomisili {
            kode_desa: kode("3507012001"),
            alamat_detail: None,
            rt: None,
            rw: None,
        },
        persetujuan: true,
        foto: foto_3_4(),
    }
}

fn wilayah_uji() -> Vec<Wilayah> {
    let data = [
        ("35", "Jawa Timur"),
        ("3507", "Kab. Malang"),
        ("350701", "Donomulyo"),
        ("3507012001", "Tulungrejo"),
        ("3573", "Kota Malang"),
    ];
    let wilayah = data.map(|(nilai, nama)| Wilayah {
        kode: kode(nilai),
        nama: nama.to_owned(),
    });
    wilayah.to_vec()
}

#[derive(Default)]
struct Uji {
    wilayah: RepositoriWilayahMemori,
    pemilik: PemilikNikMemori,
    urutan: UrutanNomorMemori,
    dpd: RepositoriDpdMemori,
    santri: RepositoriSantriMemori,
    foto: PenyimpanFotoMemori,
    log: PencatatMemori,
}

impl Uji {
    async fn baru(santri: RepositoriSantriMemori) -> Self {
        let uji = Self {
            santri,
            ..Self::default()
        };
        (&uji.wilayah).simpan_semua(&wilayah_uji()).await.unwrap();
        (&uji.dpd)
            .buat(&kode("3507"), "DPD Kab. Malang")
            .await
            .unwrap();
        uji
    }

    async fn daftarkan(
        &self,
        data: &DataSantriBaru,
        cakupan: &CakupanWilayah,
    ) -> Result<HasilPendaftaran, GagalDaftarkanSantri> {
        let port = PortPendaftaran {
            wilayah: &self.wilayah,
            validasi_nik: ValidasiNik::new(&self.wilayah, &self.pemilik),
            nomor: BuatNomorSantri::new(&self.urutan),
            dpd: &self.dpd,
            santri: &self.santri,
            foto: &self.foto,
            log: &self.log,
        };
        let konteks = KonteksAksi::web(waktu(), Some("admin-1".to_owned()));
        let pendaftar = Pendaftar {
            konteks: &konteks,
            cakupan,
        };
        DaftarkanSantri::new(port).jalankan(data, &pendaftar).await
    }
}

fn kode_galat(hasil: Result<HasilPendaftaran, GagalDaftarkanSantri>) -> Vec<&'static str> {
    match hasil {
        Err(GagalDaftarkanSantri::Isian { galat, .. }) => galat.iter().map(|g| g.kode).collect(),
        lain => panic!("bukan galat isian: {lain:?}"),
    }
}

mod san_01_daftarkan_santri {
    use super::*;

    #[tokio::test]
    async fn menyimpan_santri_dengan_nomor_domisili_dan_persetujuan() {
        let uji = Uji::baru(RepositoriSantriMemori::default()).await;

        let hasil = uji
            .daftarkan(&data(), &CakupanWilayah::Semua)
            .await
            .unwrap();

        assert_eq!(hasil.nomor.nilai(), "2612063507001");
        let tersimpan = uji
            .santri
            .semua(|s| (s.nik.clone(), s.persetujuan_oleh.clone()));
        assert_eq!(tersimpan, [("3507011203990001".into(), "admin-1".into())]);
        let domisili = uji
            .santri
            .semua(|s| (s.kode_kabkota.clone(), s.berlaku_sejak));
        assert_eq!(
            domisili,
            [(kode("3507"), Tanggal::dari(2026, 12, 6).unwrap())]
        );
    }

    #[tokio::test]
    async fn dpd_pendaftar_adalah_dpd_kabkota_domisili_bila_ada() {
        let uji = Uji::baru(RepositoriSantriMemori::default()).await;

        uji.daftarkan(&data(), &CakupanWilayah::Semua)
            .await
            .unwrap();

        assert_eq!(
            uji.santri.semua(|s| s.dpd_pendaftar_id.clone()),
            vec![Some("dpd-1".into())]
        );
    }

    #[tokio::test]
    async fn mengumpulkan_semua_kesalahan_tanpa_menyimpan_apa_pun() {
        let uji = Uji::baru(RepositoriSantriMemori::default()).await;
        let data = DataSantriBaru {
            nik: "3507015203990001".to_owned(),
            persetujuan: false,
            foto: Vec::new(),
            ..data()
        };

        let kode = kode_galat(uji.daftarkan(&data, &CakupanWilayah::Semua).await);

        let harapan = [
            "persetujuan_wajib",
            "foto_tidak_terbaca",
            "nik_jenis_kelamin_tidak_cocok",
        ];
        assert_eq!(kode, harapan);
        assert!(uji.foto.path().is_empty());
        assert!(uji.santri.semua(|s| s.id.clone()).is_empty());
    }

    #[tokio::test]
    async fn menolak_desa_yang_tidak_ada() {
        let uji = Uji::baru(RepositoriSantriMemori::default()).await;
        let mut data = data();
        data.domisili.kode_desa = kode("3507019999");

        let kode = kode_galat(uji.daftarkan(&data, &CakupanWilayah::Semua).await);

        assert_eq!(kode, ["desa_tidak_ada"]);
    }

    #[tokio::test]
    async fn foto_dihapus_dan_log_tidak_ditulis_bila_simpan_gagal() {
        let santri = RepositoriSantriMemori::gagal_dengan(GagalSimpanSantri::NikSudahDipakai);
        let uji = Uji::baru(santri).await;

        let kode = kode_galat(uji.daftarkan(&data(), &CakupanWilayah::Semua).await);

        assert_eq!(kode, ["nik_sudah_dipakai"]);
        assert!(uji.foto.path().is_empty());
        assert!(uji.log.semua().is_empty());
    }
}

mod auth_03_cakupan_dpd {
    use super::*;

    #[tokio::test]
    async fn dpd_tidak_bisa_mendaftarkan_domisili_di_luar_kabkotanya() {
        let uji = Uji::baru(RepositoriSantriMemori::default()).await;

        let cakupan = CakupanWilayah::Kabkota(kode("3573"));
        let kode = kode_galat(uji.daftarkan(&data(), &cakupan).await);

        assert_eq!(kode, ["domisili_di_luar_wilayah"]);
    }
}

mod nik_02_nik_unik {
    use super::*;

    fn pemilik(kabkota: &str) -> PemilikNik {
        PemilikNik {
            santri_id: "santri-lama".to_owned(),
            kode_kabkota: kode(kabkota),
        }
    }

    #[tokio::test]
    async fn petunjuk_pemilik_hanya_untuk_pengguna_yang_berhak() {
        let uji = Uji::baru(RepositoriSantriMemori::default()).await;
        uji.pemilik.daftarkan("3507011203990001", pemilik("3573"));

        let admin = kode_galat(uji.daftarkan(&data(), &CakupanWilayah::Semua).await);
        let dpd = kode_galat(
            uji.daftarkan(&data(), &CakupanWilayah::Kabkota(kode("3507")))
                .await,
        );

        assert_eq!(admin, ["nik_sudah_dipakai_di_wilayah"]);
        assert_eq!(dpd, ["nik_sudah_dipakai"]);
    }

    #[tokio::test]
    async fn id_pemilik_hanya_untuk_pengguna_yang_berhak() {
        let uji = Uji::baru(RepositoriSantriMemori::default()).await;
        uji.pemilik.daftarkan("3507011203990001", pemilik("3573"));

        let admin = pemilik_nik(uji.daftarkan(&data(), &CakupanWilayah::Semua).await);
        let dpd = pemilik_nik(
            uji.daftarkan(&data(), &CakupanWilayah::Kabkota(kode("3507")))
                .await,
        );

        assert_eq!(admin.as_deref(), Some("santri-lama"));
        assert_eq!(dpd, None);
    }

    fn pemilik_nik(hasil: Result<HasilPendaftaran, GagalDaftarkanSantri>) -> Option<String> {
        match hasil {
            Err(GagalDaftarkanSantri::Isian { pemilik_nik, .. }) => pemilik_nik,
            lain => panic!("bukan galat isian: {lain:?}"),
        }
    }
}

mod log_01_log_aktivitas {
    use super::*;

    #[tokio::test]
    async fn pendaftaran_dicatat_dengan_id_santri() {
        let uji = Uji::baru(RepositoriSantriMemori::default()).await;

        let hasil = uji
            .daftarkan(&data(), &CakupanWilayah::Semua)
            .await
            .unwrap();

        let entri = uji.log.semua();
        assert_eq!(entri.len(), 1);
        assert_eq!(entri[0].aksi, Aksi::SantriDibuat);
        assert_eq!(entri[0].entitas, Some(Entitas::santri(&hasil.id)));
        assert_eq!(entri[0].konteks.pengguna_id.as_deref(), Some("admin-1"));
    }
}
