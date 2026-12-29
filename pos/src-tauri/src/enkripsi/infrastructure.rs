//! Membaca status BitLocker lewat Shell Windows di PowerShell (D-99). Properti ini terbaca tanpa
//! hak admin, berbeda dengan `manage-bde` atau `Get-BitLockerVolume`.

use std::process::{Command, Output};

use super::domain::PembacaBitLocker;

/// Jendela konsol PowerShell tidak dimunculkan saat aplikasi dibuka.
#[cfg(windows)]
const TANPA_JENDELA: u32 = 0x0800_0000;

pub struct BitLockerWindows;

impl PembacaBitLocker for BitLockerWindows {
    fn baca(&self, drive: char) -> Option<u32> {
        if !drive.is_ascii_alphabetic() {
            return None;
        }
        let keluaran = jalankan_powershell(&skrip(drive)).ok()?;
        String::from_utf8_lossy(&keluaran.stdout)
            .trim()
            .parse()
            .ok()
    }
}

/// `drive` sudah satu huruf A–Z, jadi aman disusun ke dalam skrip.
fn skrip(drive: char) -> String {
    format!(
        "(New-Object -ComObject Shell.Application).NameSpace('{drive}:\\').Self\
         .ExtendedProperty('System.Volume.BitLockerProtection')"
    )
}

fn jalankan_powershell(skrip: &str) -> std::io::Result<Output> {
    let mut perintah = Command::new("powershell");
    perintah.args(["-NoProfile", "-NonInteractive", "-Command", skrip]);
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(&mut perintah, TANPA_JENDELA);
    perintah.output()
}
