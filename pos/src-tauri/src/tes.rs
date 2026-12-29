//! Pembantu tes bersama.

use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

/// Adaptor SQLite dan palsu di memori selesai pada poll pertama, jadi tes tidak butuh runtime
/// async.
pub fn selesaikan<F: Future>(future: F) -> F::Output {
    match pin!(future).poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(hasil) => hasil,
        Poll::Pending => panic!("future di tes seharusnya selesai tanpa menunggu"),
    }
}
