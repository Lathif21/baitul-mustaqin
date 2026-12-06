use crate::bersama::GalatPenyimpanan;
use crate::features::akun::domain::CakupanWilayah;
use crate::features::santri::domain::RepositoriSantri;

/// Path foto santri untuk endpoint foto (PRIV-04): `None` bila santri tidak ada, tidak punya
/// foto, atau di luar cakupan pengguna; handler menjawab 404 tanpa membedakannya (D-55).
pub struct LihatFotoSantri<S> {
    santri: S,
}

impl<S: RepositoriSantri> LihatFotoSantri<S> {
    pub fn new(santri: S) -> Self {
        Self { santri }
    }

    pub async fn jalankan(
        &self,
        santri_id: &str,
        cakupan: &CakupanWilayah,
    ) -> Result<Option<String>, GalatPenyimpanan> {
        self.santri.path_foto(santri_id, cakupan).await
    }
}
