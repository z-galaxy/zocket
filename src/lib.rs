#![doc = include_str!("../README.md")]
#![doc(html_root_url = "https://docs.rs/zocket/0.2.0")]
// The crate builds nothing on platforms other than unix, which pass no file descriptors over their
// sockets.
#![cfg(unix)]
#![deny(missing_docs, rust_2018_idioms)]

mod address;
#[cfg(any(target_os = "linux", target_os = "android"))]
mod connect;
#[cfg(any(target_os = "linux", target_os = "android"))]
pub use connect::connect_nonblocking;
mod control;
#[cfg(any(target_os = "linux", target_os = "android"))]
mod credentials;
#[cfg(any(target_os = "linux", target_os = "android"))]
pub use credentials::{Credentials, set_pass_credentials};
mod ids;
pub use ids::{Gid, Pid, Uid};
mod options;
#[cfg(any(target_os = "linux", target_os = "android"))]
pub use options::{Domain, is_listening, socket_domain};
pub use options::{SocketType, socket_type};
mod peer;
pub use peer::{PeerCredentials, peer_credentials};
mod recv;
pub use recv::{Received, recvmsg};
mod send;
#[cfg(any(target_os = "linux", target_os = "android"))]
pub use send::sendmsg_with_credentials;
#[cfg(any(target_os = "freebsd", target_os = "dragonfly"))]
pub use send::sendmsg_with_own_credentials;
pub use send::{sendmsg, sendmsg_to};

/// The most file descriptors that a read has room for, and that a send takes.
///
/// Linux passes no more than 253 along with one send, and a read takes those of one send at most,
/// so they always fit there.
pub const MAX_FDS: usize = 1024;

#[cfg(test)]
mod tests;
