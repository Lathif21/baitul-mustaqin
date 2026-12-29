//! Tanggal WIB dari sebuah waktu. WIB tidak memakai musim panas, jadi offset tetap +07.00 cukup
//! dan crate tidak butuh basis data zona waktu (D-75).

use jiff::Timestamp;
use jiff::civil::Date;
use jiff::tz::Offset;

const WIB: Offset = Offset::constant(7);

pub fn tanggal_wib(waktu: Timestamp) -> Date {
    WIB.to_datetime(waktu).date()
}
