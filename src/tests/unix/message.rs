//! What a message holds.

use std::io::IoSlice;

use crate::Message;

/// The bytes of several buffers come out as one, in order.
#[test]
fn the_bytes_of_several_buffers_come_out_as_one() {
    let buffers = [IoSlice::new(b"he"), IoSlice::new(b""), IoSlice::new(b"llo")];
    assert_eq!(&*Message::vectored(&buffers).bytes(), b"hello");
    assert!(Message::vectored(&[]).bytes().is_empty());
}
