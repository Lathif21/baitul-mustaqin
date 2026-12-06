use std::time::{Duration, SystemTime, UNIX_EPOCH};

use super::*;
use crate::features::log::domain::{Aksi, Entitas, KonteksAksi};
use crate::features::log::memori::PencatatMemori;
use crate::features::santri::memori_domisili::{BarisDomisili, RepositoriDomisiliMemori};
use crate::features::wilayah::domain::{KodeWilayah, RepositoriWilayah, Wilayah};
use crate::features::wilayah::memori::RepositoriWilayahMemori;

const SANTRI: &str = "santri-1";
const TULUNGREJO: &str = "3507012001";
const SUMBEROTO: &str = "3507012002";
const KLOJEN: &str = "3573011001";

/// 6 Desember 2026 pukul 10.00 WIB.
fn waktu() -> SystemTime {
    UNIX_EPOCH + Duration::from_secs(1_796_526_000)
}

fn tanggal(tahun: i32, bulan: u8, hari: u8) -> Tanggal {
    Tanggal::dari(tahun, bulan, hari).unwrap()
}

fn kode(nilai: &str) -> KodeWilayah {
    KodeWilayah::dari(nilai).unwrap()
}

fn dpd(kabkota: &str) -> CakupanWilayah {
    CakupanWilayah::Kabkota(kode(kabkota))
}

fn wilayah_uji() -> Vec<Wilayah> {
    let data = [
        ("3507", "Kab. Malang"),
        ("350701", "Donomulyo"),
        (TULUNGREJO, "Tulungrejo"),
        (SUMBEROTO, "Sumberoto"),
        ("3573", "Kota Malang"),
        ("357301", "Klojen"),
        (KLOJEN, "Klojen"),
    ];
    data.map(|(nilai, nama)| Wilayah {
        kode: kode(nilai),
        nama: nama.to_owned(),
    })
    .to_vec()
}

fn isian_domisili(kode_desa: &str, rt: &str) -> IsianDomisili {
    IsianDomisili {
        kode_desa: kode(kode_desa),
        alamat_detail: Some("Jl. Sintetis 1".to_owned()),
        rt: Some(rt.to_owned()),
        rw: None,
    }
}

fn pindah_ke(kode_desa: &str, tanggal_pindah: Tanggal) -> IsianPindah {
    IsianPindah {
        santri_id: SANTRI.to_owned(),
        tanggal_pindah,
        domisili: isian_domisili(kode_desa, "1"),
    }
}

fn koreksi_ke(kode_desa: &str, rt: &str) -> IsianKoreksi {
    IsianKoreksi {
        santri_id: SANTRI.to_owned(),
        domisili: isian_domisili(kode_desa, rt),
    }
}

struct Uji {
    wilayah: RepositoriWilayahMemori,
    domisili: RepositoriDomisiliMemori,
    log: PencatatMemori,
}

impl Uji {
    /// Santri di Tulungrejo (Kab. Malang) sejak 10 Januari 2025.
    async fn baru() -> Self {
        let uji = Self {
            wilayah: RepositoriWilayahMemori::default(),
            domisili: RepositoriDomisiliMemori::dengan_santri(
                SANTRI,
                TULUNGREJO,
                tanggal(2025, 1, 10),
            ),
            log: PencatatMemori::default(),
        };
        (&uji.wilayah).simpan_semua(&wilayah_uji()).await.unwrap();
        uji
    }

    fn ubah(
        &self,
    ) -> UbahDomisili<&RepositoriWilayahMemori, &RepositoriDomisiliMemori, &PencatatMemori> {
        UbahDomisili::new(&self.wilayah, &self.domisili, &self.log)
    }

    async fn pindah(
        &self,
        isian: &IsianPindah,
        cakupan: &CakupanWilayah,
    ) -> Result<HasilPindah, GagalUbahDomisili> {
        let konteks = KonteksAksi::web(waktu(), Some("pengguna-1".to_owned()));
        self.ubah()
            .pindah(
                isian,
                &Pelaku {
                    konteks: &konteks,
                    cakupan,
                },
            )
            .await
    }

    async fn koreksi(
        &self,
        isian: &IsianKoreksi,
        cakupan: &CakupanWilayah,
    ) -> Result<(), GagalUbahDomisili> {
        let konteks = KonteksAksi::web(waktu(), Some("pengguna-1".to_owned()));
        self.ubah()
            .koreksi(
                isian,
                &Pelaku {
                    konteks: &konteks,
                    cakupan,
                },
            )
            .await
    }

    fn aksi_log(&self) -> Vec<(Aksi, Option<Entitas>)> {
        let semua = self.log.semua();
        semua.into_iter().map(|e| (e.aksi, e.entitas)).collect()
    }

    fn rentang(&self) -> Vec<(String, Tanggal, Option<Tanggal>)> {
        let riwayat = self.domisili.riwayat();
        let satu = |b: BarisDomisili| (b.kode_desa, b.berlaku_sejak, b.berlaku_sampai);
        riwayat.into_iter().map(satu).collect()
    }
}

fn kode_galat<T: std::fmt::Debug>(hasil: Result<T, GagalUbahDomisili>) -> Vec<&'static str> {
    match hasil {
        Err(GagalUbahDomisili::Isian(galat)) => galat.iter().map(|g| g.kode).collect(),
        lain => panic!("bukan galat isian: {lain:?}"),
    }
}

mod san_04_pindah_domisili {
    use super::*;

    #[tokio::test]
    async fn menutup_domisili_lama_dan_menambah_domisili_terkini() {
        let uji = Uji::baru().await;
        let isian = pindah_ke(KLOJEN, tanggal(2026, 12, 1));

        let hasil = uji.pindah(&isian, &CakupanWilayah::Semua).await.unwrap();

        assert!(!hasil.is_keluar_wilayah);
        let lama = (
            TULUNGREJO.to_owned(),
            tanggal(2025, 1, 10),
            Some(tanggal(2026, 11, 30)),
        );
        let baru = (KLOJEN.to_owned(), tanggal(2026, 12, 1), None);
        assert_eq!(uji.rentang(), [lama, baru]);
    }

    #[tokio::test]
    async fn tercatat_di_log_dengan_id_santri() {
        let uji = Uji::baru().await;
        let isian = pindah_ke(KLOJEN, tanggal(2026, 12, 1));

        uji.pindah(&isian, &CakupanWilayah::Semua).await.unwrap();

        let entri = (Aksi::DomisiliDipindah, Some(Entitas::santri(SANTRI)));
        assert_eq!(uji.aksi_log(), [entri]);
    }

    #[tokio::test]
    async fn dpd_boleh_memindahkan_santri_ke_luar_wilayahnya() {
        let uji = Uji::baru().await;

        let hasil = uji
            .pindah(&pindah_ke(KLOJEN, tanggal(2026, 12, 6)), &dpd("3507"))
            .await
            .unwrap();

        assert!(hasil.is_keluar_wilayah);
    }

    #[tokio::test]
    async fn santri_di_luar_cakupan_tidak_ditemukan() {
        let uji = Uji::baru().await;

        let hasil = uji
            .pindah(&pindah_ke(KLOJEN, tanggal(2026, 12, 6)), &dpd("3573"))
            .await;

        assert!(matches!(
            hasil,
            Err(GagalUbahDomisili::SantriTidakDitemukan)
        ));
        assert!(uji.aksi_log().is_empty());
    }

    #[tokio::test]
    async fn menolak_tanggal_rt_dan_desa_yang_salah_sekaligus() {
        let uji = Uji::baru().await;
        let mut isian = pindah_ke("3507012999", tanggal(2026, 12, 7));
        isian.domisili.rt = Some("12a".to_owned());

        let hasil = uji.pindah(&isian, &CakupanWilayah::Semua).await;

        assert_eq!(
            kode_galat(hasil),
            [
                "tanggal_pindah_di_masa_depan",
                "rt_tidak_valid",
                "desa_tidak_ada"
            ]
        );
        assert_eq!(uji.rentang().len(), 1);
        assert!(uji.aksi_log().is_empty());
    }
}

mod san_04_koreksi_alamat {
    use super::*;

    #[tokio::test]
    async fn mengubah_domisili_terkini_tanpa_riwayat_baru() {
        let uji = Uji::baru().await;

        uji.koreksi(&koreksi_ke(SUMBEROTO, "3"), &dpd("3507"))
            .await
            .unwrap();

        let riwayat = uji.domisili.riwayat();
        assert_eq!(riwayat.len(), 1);
        assert_eq!(riwayat[0].kode_desa, SUMBEROTO);
        assert_eq!(riwayat[0].rt.as_deref(), Some("3"));
        assert_eq!(riwayat[0].berlaku_sejak, tanggal(2025, 1, 10));
        assert_eq!(
            uji.aksi_log(),
            [(Aksi::AlamatDikoreksi, Some(Entitas::santri(SANTRI)))]
        );
    }

    #[tokio::test]
    async fn dpd_tidak_boleh_mengoreksi_ke_kabkota_lain() {
        let uji = Uji::baru().await;

        let hasil = uji.koreksi(&koreksi_ke(KLOJEN, "3"), &dpd("3507")).await;

        assert_eq!(kode_galat(hasil), ["domisili_di_luar_wilayah"]);
        assert_eq!(uji.domisili.riwayat()[0].kode_desa, TULUNGREJO);
    }

    #[tokio::test]
    async fn santri_di_luar_cakupan_tidak_ditemukan() {
        let uji = Uji::baru().await;

        let hasil = uji.koreksi(&koreksi_ke(KLOJEN, "3"), &dpd("3573")).await;

        assert!(matches!(
            hasil,
            Err(GagalUbahDomisili::SantriTidakDitemukan)
        ));
    }
}
