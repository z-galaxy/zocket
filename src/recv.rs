//! Reads of a socket, with the file descriptors and credentials that come along with the bytes.

use std::{
    io::{self, IoSliceMut},
    mem,
    os::fd::{AsRawFd, BorrowedFd, OwnedFd},
};

#[cfg(any(target_os = "linux", target_os = "android"))]
use crate::{Credentials, Domain, SocketType};
use crate::{Socket, control};

/// What one read of a socket received: see [`Socket::recv`].
#[derive(Debug)]
#[non_exhaustive]
pub struct Received {
    /// How many bytes came, at the start of the buffer.
    pub len: usize,
    /// The file descriptors that came along with the bytes, in the order that they were sent.
    pub fds: Vec<OwnedFd>,
    /// Whether the datagram that came was longer than the buffer, which holds as much of it as it
    /// has room for: the rest is lost.
    ///
    /// The bytes of a stream that don't fit in the buffer stay in the socket for the next read, so
    /// a read of a stream socket is never truncated.
    pub truncated: bool,
    /// Whether some of the control data that came along with the bytes was dropped: file
    /// descriptors, which are then missing from [`fds`](Self::fds), credentials, or other control
    /// data that the socket asks for.
    ///
    /// The kernel drops what a read has no room for. That can be control data that the kernel adds
    /// itself for a socket that asks for it, such as a timestamp (`SO_TIMESTAMP`) or the file
    /// descriptor of the sender's process (`SO_PASSPIDFD`), above all in a read of
    /// [`Socket::recv_without_fds`], which has little room on Linux and Android. That method also
    /// sets this where it closes the file descriptors that came along. So this can be set where
    /// the peer sent no file descriptors, and doesn't tell alone that it did.
    ///
    /// On Linux and Android, the kernel drops the file descriptors that it can't give the process,
    /// such as when the process has as many open as its limit (`RLIMIT_NOFILE`) allows, or when a
    /// security module refuses it one, and the read takes the bytes all the same. On FreeBSD and
    /// Apple's platforms, the read fails instead, and drops the file descriptors, but leaves the
    /// bytes in the socket: the next read takes them, without their file descriptors and without
    /// this flag.
    pub control_truncated: bool,
    /// The credentials of the process that sent the bytes, if the socket receives them: see
    /// [`Socket::set_pass_credentials`].
    ///
    /// This field is only available on Linux and Android.
    #[cfg(any(target_os = "linux", target_os = "android"))]
    pub credentials: Option<Credentials>,
}

impl Socket<BorrowedFd<'_>> {
    /// Receives bytes into `buffer`, with room for `N` bytes of control messages.
    pub(crate) fn recv_with_space<const N: usize>(self, buffer: &mut [u8]) -> io::Result<Received> {
        let mut iov = [IoSliceMut::new(buffer)];
        let mut control = control::Buffer::<N>::new();
        // SAFETY: All zeros is a valid `msghdr`: null pointers, zero lengths, and the padding that
        // some platforms have.
        let mut msg: libc::msghdr = unsafe { mem::zeroed() };
        // `IoSliceMut` has the layout of an `iovec` on unix.
        msg.msg_iov = iov.as_mut_ptr().cast();
        msg.msg_iovlen = 1;
        msg.msg_control = control.as_mut_ptr().cast();
        msg.msg_controllen = N as _;

        // SAFETY: `msg` points to `iov`, which points to `buffer`, and to `control`, each with room
        // for as many bytes as it says, all of which outlive the call, and the socket stays open
        // for as long as the call lasts.
        let len = unsafe { libc::recvmsg(self.as_raw_fd(), &mut msg, control::RECV_FLAGS) };
        let Ok(len) = usize::try_from(len) else {
            let e = io::Error::last_os_error();
            // On Linux, a peer that closes its end with bytes of ours unread in it makes our read
            // fail with ECONNRESET. A unix stream socket fails so only once the reads before took
            // all that the peer sent, and the reads after it read nothing. So this is the end of
            // the input, with nothing lost. A socket of datagrams fails so before its datagrams are
            // read, and the reset of a TCP connection can lose bytes that the peer sent. Those are
            // errors.
            #[cfg(any(target_os = "linux", target_os = "android"))]
            if e.raw_os_error() == Some(libc::ECONNRESET)
                && self.domain().ok() == Some(Domain::UNIX)
                && self.socket_type().ok() == Some(SocketType::STREAM)
            {
                return Ok(Received {
                    len: 0,
                    fds: Vec::new(),
                    truncated: false,
                    control_truncated: false,
                    credentials: None,
                });
            }

            return Err(e);
        };
        // SAFETY: `msg` is what the call returned, with the control messages that it wrote, and the
        // file descriptors in them, which nothing owns yet.
        let incoming = unsafe { control::Incoming::read(&msg) };

        Ok(Received {
            len,
            fds: incoming.fds,
            truncated: msg.msg_flags & libc::MSG_TRUNC != 0,
            control_truncated: incoming.dropped || msg.msg_flags & libc::MSG_CTRUNC != 0,
            #[cfg(any(target_os = "linux", target_os = "android"))]
            credentials: incoming.credentials,
        })
    }
}
