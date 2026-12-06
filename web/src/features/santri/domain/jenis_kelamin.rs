/// Jenis kelamin santri (D-14): `L` atau `P`, kode yang sama di database dan tampilan.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JenisKelamin {
    L,
    P,
}

impl JenisKelamin {
    pub fn kode(self) -> &'static str {
        match self {
            Self::L => "L",
            Self::P => "P",
        }
    }

    pub fn dari_kode(kode: &str) -> Option<Self> {
        match kode {
            "L" => Some(Self::L),
            "P" => Some(Self::P),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn san_01_kode_jenis_kelamin_bisa_dibaca_kembali() {
        for jenis in [JenisKelamin::L, JenisKelamin::P] {
            assert_eq!(JenisKelamin::dari_kode(jenis.kode()), Some(jenis));
        }
        assert_eq!(JenisKelamin::dari_kode("X"), None);
    }
}
