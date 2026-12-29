use super::*;
use crate::bersama::Tanggal;

fn lahir() -> Option<Tanggal> {
    Tanggal::dari(2001, 2, 3).ok()
}

mod d_103_isi_sidik {
    use super::*;

    #[test]
    fn memuat_nomor_lama_nama_dan_tanggal_lahir_yang_dinormalkan() {
        let kunci = KunciSantriLama::dari(Some(" A-17 "), "  Ahmad   Fauzi ", lahir());

        assert_eq!(isi_sidik(&kunci), "santri_lama|A-17|ahmad fauzi|2001-02-03");
    }

    #[test]
    fn tanpa_nomor_lama_dan_tanggal_lahir_bagiannya_kosong() {
        let kunci = KunciSantriLama::dari(None, "Ahmad Fauzi", None);

        assert_eq!(isi_sidik(&kunci), "santri_lama||ahmad fauzi|");
    }

    #[test]
    fn baris_impor_ulang_yang_sama_menghasilkan_isi_yang_sama() {
        let dihapus = KunciSantriLama::dari(Some("A-17"), "Ahmad Fauzi", lahir());
        let baris_impor = KunciSantriLama::dari(Some(" A-17 "), "AHMAD  FAUZI", lahir());

        assert_eq!(isi_sidik(&dihapus), isi_sidik(&baris_impor));
    }

    #[test]
    fn tanggal_lahir_lain_menghasilkan_isi_lain() {
        let dihapus = KunciSantriLama::dari(None, "Ahmad Fauzi", lahir());
        let lain = KunciSantriLama::dari(None, "Ahmad Fauzi", Tanggal::dari(2001, 2, 4).ok());

        assert_ne!(isi_sidik(&dihapus), isi_sidik(&lain));
    }
}
