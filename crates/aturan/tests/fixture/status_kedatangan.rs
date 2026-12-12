use aturan::kedatangan::{StatusKedatangan, urutan_kedatangan};
use serde_json::{Value, json};

pub fn jalankan(input: &Value) -> Value {
    let sebelumnya = input["sebelumnya"]
        .as_u64()
        .map(|jumlah| u32::try_from(jumlah).unwrap());
    let ke_di_sistem = u32::try_from(input["ke_di_sistem"].as_u64().unwrap()).unwrap();
    let urutan = urutan_kedatangan(sebelumnya, ke_di_sistem);
    json!({ "urutan": urutan, "status": nama_status(StatusKedatangan::dari_urutan(urutan)) })
}

fn nama_status(status: StatusKedatangan) -> String {
    match status {
        StatusKedatangan::BelumPernah => "belum_pernah".to_owned(),
        StatusKedatangan::Ke(urutan) => format!("ke_{urutan}"),
        StatusKedatangan::Sering => "sering".to_owned(),
    }
}
