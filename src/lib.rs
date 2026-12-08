#![doc = include_str!("../README.md")]
#![doc(html_root_url = "https://docs.rs/zocket/0.1.0")]
// The crate builds nothing on platforms other than unix, which pass no file descriptors over their
// sockets.
#![cfg(unix)]
#![deny(missing_docs, rust_2018_idioms)]
