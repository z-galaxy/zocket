//! Connecting to a unix socket without waiting for the listener.

use std::{
    io,
    os::{
        fd::{AsRawFd, FromRawFd, OwnedFd},
        unix::net::{SocketAddr, UnixStream},
    },
    ptr,
};

use crate::address;

/// Connects a new non-blocking unix stream socket to `address`, without waiting for the listener
/// to accept the connection.
///
/// The socket is close-on-exec, and this makes one attempt to connect it. If the listener's accept
/// queue is full, this fails at once with [`io::ErrorKind::WouldBlock`], where
/// [`UnixStream::connect_addr`] would wait. So a listener that no longer accepts connections, such
/// as a hung one, can't block the caller. The returned stream stays non-blocking;
/// [`UnixStream::set_nonblocking`] changes that.
///
/// # Errors
///
/// The error of the call, such as one of these kinds:
///
/// * [`io::ErrorKind::WouldBlock`] if the listener's accept queue is full.
/// * [`io::ErrorKind::ConnectionRefused`] if no one listens on the socket at `address`, or no
///   socket has its abstract name.
/// * [`io::ErrorKind::NotFound`] if no file exists at its path.
///
/// Or an [`io::ErrorKind::InvalidInput`] error if `address` is unnamed, or its path is too long to
/// end with a nul byte.
///
/// # Example
///
/// ```
/// use std::{
///     io,
///     os::unix::net::{SocketAddr, UnixListener},
/// };
///
/// let path = std::env::temp_dir().join(format!("zocket-example-{}", std::process::id()));
/// let address = SocketAddr::from_pathname(&path)?;
/// {
///     let _listener = UnixListener::bind_addr(&address)?;
///     let _client = zocket::connect_nonblocking(&address)?;
/// }
///
/// // The socket file stays, but no one listens on it anymore.
/// let error = zocket::connect_nonblocking(&address).unwrap_err();
/// assert_eq!(error.kind(), io::ErrorKind::ConnectionRefused);
/// std::fs::remove_file(&path)?;
/// # Ok::<(), io::Error>(())
/// ```
pub fn connect_nonblocking(address: &SocketAddr) -> io::Result<UnixStream> {
    let (addr, len) = address::sockaddr_un(address)?;
    // SAFETY: The call has no preconditions.
    let fd = unsafe {
        libc::socket(
            libc::AF_UNIX,
            libc::SOCK_STREAM | libc::SOCK_NONBLOCK | libc::SOCK_CLOEXEC,
            0,
        )
    };
    if fd < 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: The call opened `fd` for this process, and nothing else owns it.
    let socket = unsafe { OwnedFd::from_raw_fd(fd) };
    // SAFETY: `addr` is an address of `len` bytes, which the call reads, and `socket` stays open
    // for as long as the call lasts.
    let ret = unsafe { libc::connect(socket.as_raw_fd(), ptr::from_ref(&addr).cast(), len) };
    if ret < 0 {
        return Err(io::Error::last_os_error());
    }

    Ok(UnixStream::from(socket))
}
