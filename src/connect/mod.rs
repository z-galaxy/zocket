//! Connecting a socket without waiting for the connection to be made.

#[cfg(not(windows))]
mod posix;
#[cfg(windows)]
mod windows;

#[cfg(unix)]
use std::os::unix::net::{SocketAddr, UnixStream};
use std::{
    io,
    net::{self, TcpStream},
};

#[cfg(not(windows))]
use libc::{AF_INET, AF_INET6};
#[cfg(windows)]
use windows_sys::Win32::Networking::WinSock::{AF_INET, AF_INET6};

#[cfg(not(windows))]
use self::posix::StreamSocket;
#[cfg(windows)]
use self::windows::StreamSocket;
use crate::address::Address;

/// Connects a new non-blocking unix stream socket to `address`, without waiting for the listener
/// to accept the connection.
///
/// Like the sockets that std makes, the socket is close-on-exec, and on Apple's platforms, FreeBSD,
/// NetBSD and DragonFly it has `SO_NOSIGPIPE` set, so that a write to it once its peer has gone
/// fails rather than raise `SIGPIPE`. The returned stream stays non-blocking;
/// [`UnixStream::set_nonblocking`] changes that.
///
/// This makes one attempt to connect the socket. On Linux and Android, if the listener's accept
/// queue is full, this fails at once with [`io::ErrorKind::WouldBlock`], where
/// [`UnixStream::connect_addr`] would wait. So a listener that no longer accepts connections, such
/// as a hung one, can't block the caller. The BSDs and Apple's platforms refuse a connection to a
/// listener whose queue is full, blocking or not.
///
/// A connection that the platform can't make at once, which `connect(2)` leaves under way on a
/// non-blocking socket (`EINPROGRESS`), is under way when this returns, as
/// [`Connection::under_way`] tells. Linux, Android, FreeBSD and Apple's platforms make a
/// connection to a unix socket at once, or fail it.
///
/// # Errors
///
/// The error of the call, such as one of these kinds:
///
/// * [`io::ErrorKind::WouldBlock`] if the listener's accept queue is full, on Linux and Android.
/// * [`io::ErrorKind::ConnectionRefused`] if no one listens on the socket at `address`, or no
///   socket has its abstract name, or, on the BSDs and Apple's platforms, the listener's accept
///   queue is full.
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
///     let _connection = zocket::connect_nonblocking(&address)?;
/// }
///
/// // The socket file stays, but no one listens on it anymore.
/// let error = zocket::connect_nonblocking(&address).unwrap_err();
/// assert_eq!(error.kind(), io::ErrorKind::ConnectionRefused);
/// std::fs::remove_file(&path)?;
/// # Ok::<(), io::Error>(())
/// ```
#[cfg(unix)]
pub fn connect_nonblocking(address: &SocketAddr) -> io::Result<Connection<UnixStream>> {
    let address = Address::try_from(address)?;

    StreamSocket::new(libc::AF_UNIX)?.connect(&address)
}

/// Connects a new non-blocking TCP socket to `address`, without waiting for the connection to be
/// made.
///
/// Like the sockets that std makes, the socket is close-on-exec on unix platforms, and on Apple's
/// platforms, FreeBSD, NetBSD and DragonFly it has `SO_NOSIGPIPE` set, so that a write to it once
/// its peer has gone fails rather than raise `SIGPIPE`. On Windows, no child process inherits it.
/// The returned stream stays non-blocking; [`TcpStream::set_nonblocking`] changes that.
///
/// This makes one attempt to connect the socket, and the connection is usually still under way
/// when this returns, as [`Connection::under_way`] tells: making it takes a round trip to the
/// peer.
///
/// # Errors
///
/// The error of the call that makes the socket or of the one that connects it, such as
/// [`io::ErrorKind::ConnectionRefused`] where the platform finds at once that no one listens at
/// `address`. A connection that fails once it is under way fails later, and
/// [`TcpStream::take_error`] then tells how.
///
/// # Example
///
/// ```
/// use std::net::{Ipv4Addr, TcpListener};
///
/// let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
/// let connection = zocket::connect_tcp_nonblocking(&listener.local_addr()?)?;
///
/// // The listener takes the connection once it is made, whether or not it was under way when the
/// // connect returned.
/// let (_server, peer) = listener.accept()?;
/// // Where the connection was under way, the stream is used once it has turned writable, which the
/// // caller waits for with the async runtime that it runs on, say.
/// if !connection.under_way {
///     assert_eq!(connection.stream.local_addr()?, peer);
/// }
/// # Ok::<(), std::io::Error>(())
/// ```
pub fn connect_tcp_nonblocking(address: &net::SocketAddr) -> io::Result<Connection<TcpStream>> {
    match address {
        net::SocketAddr::V4(address) => {
            StreamSocket::new(AF_INET)?.connect(&Address::from(address))
        }
        net::SocketAddr::V6(address) => {
            StreamSocket::new(AF_INET6)?.connect(&Address::from(address))
        }
    }
}

/// A stream that [`connect_tcp_nonblocking`], or `connect_nonblocking` on unix platforms,
/// connected or started to connect.
#[derive(Debug)]
#[non_exhaustive]
pub struct Connection<S> {
    /// The stream, non-blocking.
    pub stream: S,
    /// Whether the connection is still under way: the caller then waits for it to be made, or to
    /// fail, before it uses the stream. Otherwise, the connection is made, and the stream can be
    /// used at once.
    ///
    /// The stream turns writable once the connection is made or has failed, and its `take_error`
    /// then tells if it failed. A connection that failed may be reported otherwise: on some
    /// platforms, Apple's among them, `poll(2)` reports the stream hung up (`POLLHUP`) rather than
    /// writable, and on Windows, `select` reports it in its set of exceptions.
    ///
    /// A TCP connection is usually under way, as making it takes a round trip to the peer. Linux,
    /// Android, FreeBSD and Apple's platforms make a connection to a unix socket at once, or fail
    /// it, so there that one is never under way.
    pub under_way: bool,
}
