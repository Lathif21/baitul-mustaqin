use std::time::Duration;

use super::*;
use crate::features::akun::memori_perangkat::{PembuatTokenUrut, RepositoriPerangkatMemori};
use crate::features::log::memori::PencatatMemori;

#[derive(Default)]
struct Uji {
    perangkat: RepositoriPerangkatMemori,
    token: PembuatTokenUrut,
    log: PencatatMemori,
}

type KelolaUji<'a> =
    KelolaPerangkat<&'a RepositoriPerangkatMemori, &'a PembuatTokenUrut, &'a PencatatMemori>;

impl Uji {
    fn kelola(&self) -> KelolaUji<'_> {
        let port = PortKelolaPerangkat {
            perangkat: &self.perangkat,
            pembuat_token: &self.token,
            log: &self.log,
        };
        KelolaPerangkat::new(port, KonteksAksi::web(pukul(0), Some("admin-1".to_owned())))
    }

    async fn kenali(&self, token: &str) -> Option<PerangkatPos> {
        KenaliPerangkat::new(&self.perangkat)
            .jalankan(token, pukul(60))
            .await
            .unwrap()
    }

    fn aksi_log(&self) -> Vec<Aksi> {
        self.log.semua().iter().map(|entri| entri.aksi).collect()
    }
}

fn pukul(detik: u64) -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::from_secs(1_800_000_000 + detik)
}

mod auth_05_perangkat_pos {
    use super::*;

    #[tokio::test]
    async fn perangkat_baru_hanya_menyimpan_hash_tokennya() {
        let uji = Uji::default();

        let terdaftar = uji.kelola().daftarkan("Pos Utama").await.unwrap();

        assert_eq!(uji.perangkat.hash(&terdaftar.id), terdaftar.token.hash());
        assert_eq!(uji.aksi_log(), vec![Aksi::PerangkatDidaftarkan]);
    }

    #[tokio::test]
    async fn token_aktif_dikenali_dan_waktu_sinkron_tercatat() {
        let uji = Uji::default();
        let terdaftar = uji.kelola().daftarkan("Pos Utama").await.unwrap();

        let perangkat = uji.kenali(terdaftar.token.teks()).await.unwrap();

        assert_eq!(perangkat.nama, "Pos Utama");
        let ringkasan = LihatPerangkat::new(&uji.perangkat)
            .temukan(&perangkat.id)
            .await
            .unwrap();
        assert_eq!(ringkasan.terakhir_sinkron_at, Some(pukul(60)));
    }

    #[tokio::test]
    async fn token_yang_tidak_dikenal_ditolak() {
        let uji = Uji::default();
        uji.kelola().daftarkan("Pos Utama").await.unwrap();

        assert_eq!(uji.kenali("token-karangan").await, None);
    }

    #[tokio::test]
    async fn token_yang_dicabut_ditolak() {
        let uji = Uji::default();
        let terdaftar = uji.kelola().daftarkan("Pos Utama").await.unwrap();

        uji.kelola().cabut_token(&terdaftar.id).await.unwrap();

        assert_eq!(uji.kenali(terdaftar.token.teks()).await, None);
        assert_eq!(uji.aksi_log()[1], Aksi::TokenPerangkatDicabut);
    }

    #[tokio::test]
    async fn token_baru_menggantikan_token_lama() {
        let uji = Uji::default();
        let terdaftar = uji.kelola().daftarkan("Pos Utama").await.unwrap();
        uji.kelola().cabut_token(&terdaftar.id).await.unwrap();

        let baru = uji.kelola().buat_token_baru(&terdaftar.id).await.unwrap();

        assert_eq!(uji.kenali(terdaftar.token.teks()).await, None);
        assert!(uji.kenali(baru.teks()).await.is_some());
        assert_eq!(uji.aksi_log()[2], Aksi::TokenPerangkatDibuat);
    }

    #[tokio::test]
    async fn perangkat_yang_tidak_ada_tidak_ditemukan() {
        let uji = Uji::default();

        let cabut = uji.kelola().cabut_token("perangkat-karangan").await;
        let baru = uji.kelola().buat_token_baru("perangkat-karangan").await;

        assert!(matches!(cabut, Err(GagalKelolaPerangkat::TidakDitemukan)));
        assert!(matches!(baru, Err(GagalKelolaPerangkat::TidakDitemukan)));
        assert!(uji.aksi_log().is_empty());
    }
}
