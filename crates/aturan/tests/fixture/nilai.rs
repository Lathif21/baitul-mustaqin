//! Pembaca nilai JSON fixture.

use jiff::Timestamp;
use serde_json::Value;

pub fn waktu(nilai: &Value) -> Timestamp {
    nilai.as_str().unwrap().parse().unwrap()
}

pub fn waktu_opsional(nilai: &Value) -> Option<Timestamp> {
    (!nilai.is_null()).then(|| waktu(nilai))
}

pub fn teks(nilai: &Value) -> &str {
    nilai.as_str().unwrap()
}
