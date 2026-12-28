//! Membuat konteks Tauri. Perintah tiap fitur yang terdaftar sebagai plugin di dalam aplikasi
//! (misalnya `pembaruan`, D-98) mendapat izin `<plugin>:default` untuk dipakai di capability.

use tauri_build::{Attributes, DefaultPermissionRule, InlinedPlugin};

fn main() -> tauri_build::Result<()> {
    let pembaruan = InlinedPlugin::new()
        .commands(&["periksa", "pasang"])
        .default_permission(DefaultPermissionRule::AllowAllCommands);
    tauri_build::try_build(Attributes::new().plugin("pembaruan", pembaruan))
}
