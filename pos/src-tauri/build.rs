//! Membuat konteks Tauri. Perintah fitur yang terdaftar sebagai plugin di dalam aplikasi
//! (`pembaruan`, D-98; `enkripsi`, D-99) mendapat izin `<plugin>:default` untuk capability.

use tauri_build::{Attributes, DefaultPermissionRule, InlinedPlugin};

fn main() -> tauri_build::Result<()> {
    let pembaruan = InlinedPlugin::new()
        .commands(&["periksa", "pasang"])
        .default_permission(DefaultPermissionRule::AllowAllCommands);
    let enkripsi = InlinedPlugin::new()
        .commands(&["status_bitlocker"])
        .default_permission(DefaultPermissionRule::AllowAllCommands);
    let atribut = Attributes::new()
        .plugin("pembaruan", pembaruan)
        .plugin("enkripsi", enkripsi);
    tauri_build::try_build(atribut)
}
