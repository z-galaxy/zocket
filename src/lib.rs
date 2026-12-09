#![doc = include_str!("../README.md")]
#![doc(html_root_url = "https://docs.rs/zocket/0.2.0")]
// The crate builds nothing on platforms other than unix, which pass no file descriptors over their
// sockets.
#![cfg(unix)]
#![deny(missing_docs, rust_2018_idioms)]

mod address;
mod control;
#[cfg(any(target_os = "linux", target_os = "android"))]
mod credentials;
#[cfg(any(target_os = "linux", target_os = "android"))]
pub use credentials::{Credentials, set_pass_credentials};
mod ids;
pub use ids::{Gid, Pid, Uid};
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

/// The type of the socket `socket` (`SO_TYPE`), such as `SOCK_STREAM`, unless the call fails.
#[cfg(any(target_os = "linux", target_os = "android"))]
fn socket_type(socket: std::os::fd::BorrowedFd<'_>) -> Option<libc::c_int> {
    use std::os::fd::AsRawFd;

    let mut kind: libc::c_int = 0;
    let mut len = size_of::<libc::c_int>() as libc::socklen_t;
    // SAFETY: `kind` has room for the `len` bytes that the call writes at most, and `socket` stays
    // open for as long as the call lasts.
    let ret = unsafe {
        libc::getsockopt(
            socket.as_raw_fd(),
            libc::SOL_SOCKET,
            libc::SO_TYPE,
            std::ptr::from_mut(&mut kind).cast(),
            &mut len,
        )
    };

    (ret == 0).then_some(kind)
}

#[cfg(test)]
mod tests;
