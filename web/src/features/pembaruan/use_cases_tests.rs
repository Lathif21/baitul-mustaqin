use super::*;
use crate::features::pembaruan::domain::{RilisPos, VersiPos};
use crate::features::pembaruan::memori::GudangRilisMemori;

fn versi(teks: &str) -> VersiPos {
    VersiPos::dari_teks(teks).expect("versi uji sah")
}

fn rilis(teks: &str) -> RilisPos {
    RilisPos {
        versi: versi(teks),
        tanda_tangan: format!("tanda-tangan-{teks}"),
        catatan: format!("Catatan {teks}"),
    }
}

mod op_15_cari_pembaruan {
    use super::*;

    #[tokio::test]
    async fn mengembalikan_rilis_terbaru_beserta_tanda_tangannya() {
        let gudang = GudangRilisMemori {
            rilis: vec![rilis("0.1.0"), rilis("0.2.0"), rilis("0.1.5")],
        };

        let hasil = CariPembaruan::new(&gudang).jalankan(versi("0.1.0")).await;

        assert_eq!(hasil.ok().flatten(), Some(rilis("0.2.0")));
    }

    #[tokio::test]
    async fn kosong_bila_perangkat_sudah_memakai_versi_terbaru() {
        let gudang = GudangRilisMemori {
            rilis: vec![rilis("0.1.0")],
        };

        let hasil = CariPembaruan::new(&gudang).jalankan(versi("0.1.0")).await;

        assert_eq!(hasil.ok().flatten(), None);
    }
}
