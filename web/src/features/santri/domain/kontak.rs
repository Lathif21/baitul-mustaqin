use crate::bersama::KodeKesalahan;

const DIGIT_HP_MIN: usize = 10;
const DIGIT_HP_MAKS: usize = 13;

/// Nomor seluler Indonesia, disimpan dalam bentuk `08…` (D-60).
#[derive(Clone, PartialEq, Eq)]
pub struct NoHp(String);

#[derive(Debug, thiserror::Error)]
#[error("nomor HP tidak valid")]
pub struct NoHpTidakValid;

impl KodeKesalahan for NoHpTidakValid {
    fn kode(&self) -> &'static str {
        "no_hp_tidak_valid"
    }
}

impl NoHp {
    /// Menerima `08…`, `628…`, atau `+628…`, dengan spasi atau strip.
    pub fn dari(isian: &str) -> Result<Self, NoHpTidakValid> {
        let tanpa_pemisah: String = isian.chars().filter(|c| !matches!(c, ' ' | '-')).collect();
        let lokal = match tanpa_pemisah
            .strip_prefix("+62")
            .or(tanpa_pemisah.strip_prefix("62"))
        {
            Some(sisa) => format!("0{sisa}"),
            None => tanpa_pemisah,
        };
        let sah = lokal.starts_with("08")
            && (DIGIT_HP_MIN..=DIGIT_HP_MAKS).contains(&lokal.len())
            && lokal.bytes().all(|b| b.is_ascii_digit());
        if !sah {
            return Err(NoHpTidakValid);
        }
        Ok(Self(lokal))
    }

    pub fn nilai(&self) -> &str {
        &self.0
    }
}

/// Isi tidak ditampilkan di Debug agar tidak bocor ke log (PRIV-01).
impl std::fmt::Debug for NoHp {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("NoHp(..)")
    }
}

/// Email santri (opsional), disimpan dalam huruf kecil.
#[derive(Clone, PartialEq, Eq)]
pub struct Email(String);

#[derive(Debug, thiserror::Error)]
#[error("email tidak valid")]
pub struct EmailTidakValid;

impl KodeKesalahan for EmailTidakValid {
    fn kode(&self) -> &'static str {
        "email_tidak_valid"
    }
}

impl Email {
    pub fn dari(isian: &str) -> Result<Self, EmailTidakValid> {
        let email = isian.trim().to_lowercase();
        let Some((nama, domain)) = email.split_once('@') else {
            return Err(EmailTidakValid);
        };
        let domain_sah = domain.contains('.') && !domain.starts_with('.') && !domain.ends_with('.');
        let sah = !nama.is_empty() && domain_sah && !domain.contains('@');
        if !sah || email.contains(char::is_whitespace) {
            return Err(EmailTidakValid);
        }
        Ok(Self(email))
    }

    pub fn nilai(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Debug for Email {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Email(..)")
    }
}

#[cfg(test)]
#[path = "kontak_tests.rs"]
mod tests;
