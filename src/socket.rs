//! The type that the calls on a socket are methods of.

use std::{
    io,
    os::fd::{AsFd, AsRawFd, BorrowedFd, RawFd},
};

use crate::SocketType;
#[cfg(any(target_os = "linux", target_os = "android"))]
use crate::{Domain, options::SO_PASSRIGHTS};

/// A socket, whose options this reads and sets.
///
/// This wraps a socket that std or an async runtime made. `S` is that socket, a reference to it, or
/// its file descriptor. Creating a `Socket` makes no system call. So a program that keeps its
/// socket elsewhere can wrap a reference to it for each call.
///
/// # Example
///
/// ```
/// use std::os::{fd::OwnedFd, unix::net::UnixStream};
///
/// use zocket::{Socket, SocketType};
///
/// let (stream, _peer) = UnixStream::pair()?;
/// assert_eq!(Socket::new(&stream).socket_type()?, SocketType::STREAM);
///
/// let socket = Socket::new(OwnedFd::from(stream));
/// assert_eq!(socket.socket_type()?, SocketType::STREAM);
/// let _stream = UnixStream::from(socket.into_inner());
/// # Ok::<(), std::io::Error>(())
/// ```
#[derive(Clone, Copy, Debug)]
pub struct Socket<S>(S);

impl<S> Socket<S>
where
    S: AsFd,
{
    /// A wrapper of `socket`.
    ///
    /// This doesn't check that `socket` is a socket. The calls on a file descriptor of anything
    /// else fail.
    pub const fn new(socket: S) -> Self {
        Self(socket)
    }

    /// Sets whether this unix socket receives the credentials of the sender along with each message
    /// (`SO_PASSCRED`). [`recvmsg`](crate::recvmsg) hands them out as
    /// [`Received::credentials`](crate::Received::credentials).
    ///
    /// This method is only available on Linux and Android.
    ///
    /// # Errors
    ///
    /// The error of the call. It fails if the file descriptor is not a socket.
    #[cfg(any(target_os = "linux", target_os = "android"))]
    pub fn set_pass_credentials(&self, pass: bool) -> io::Result<()> {
        let value = libc::c_int::from(pass);
        // SAFETY: The option is a `c_int`.
        unsafe { self.set_option(libc::SOL_SOCKET, libc::SO_PASSCRED, &value) }
    }

    /// Sets whether this unix socket takes the file descriptors that its peer sends it
    /// (`SO_PASSRIGHTS`). A socket takes them by default.
    ///
    /// A send of file descriptors to a socket that doesn't take them fails with
    /// [`io::ErrorKind::PermissionDenied`] (`EPERM`), so that none are queued in it. A connection
    /// that a listening socket accepts takes them if the listener did when the client connected. So
    /// setting this on a listener leaves the connections that already wait to be accepted as they
    /// are.
    ///
    /// This method is only available on Linux and Android.
    ///
    /// # Errors
    ///
    /// The error of the call. Before Linux 6.16, the kernel has no such option, and the call fails
    /// with `ENOPROTOOPT`. For a socket other than a unix one, it fails with
    /// [`io::ErrorKind::Unsupported`] (`EOPNOTSUPP`).
    #[cfg(any(target_os = "linux", target_os = "android"))]
    pub fn set_pass_fds(&self, pass: bool) -> io::Result<()> {
        let value = libc::c_int::from(pass);
        // SAFETY: The option is a `c_int`.
        unsafe { self.set_option(libc::SOL_SOCKET, SO_PASSRIGHTS, &value) }
    }

    /// The type of the socket (`SO_TYPE`).
    ///
    /// # Errors
    ///
    /// The error of the call. It fails if the file descriptor is not a socket.
    ///
    /// # Example
    ///
    /// ```
    /// use std::os::unix::net::{UnixDatagram, UnixStream};
    ///
    /// use zocket::{Socket, SocketType};
    ///
    /// let (stream, _) = UnixStream::pair()?;
    /// assert_eq!(Socket::new(&stream).socket_type()?, SocketType::STREAM);
    ///
    /// let (datagrams, _) = UnixDatagram::pair()?;
    /// assert_eq!(Socket::new(&datagrams).socket_type()?, SocketType::DGRAM);
    /// # Ok::<(), std::io::Error>(())
    /// ```
    pub fn socket_type(&self) -> io::Result<SocketType> {
        // SAFETY: The option is a `c_int`.
        unsafe { self.option(libc::SOL_SOCKET, libc::SO_TYPE) }.map(SocketType::from_raw)
    }

    /// The domain of the socket (`SO_DOMAIN`): the family of its addresses.
    ///
    /// This method is only available on Linux and Android.
    ///
    /// # Errors
    ///
    /// The error of the call. It fails if the file descriptor is not a socket.
    ///
    /// # Example
    ///
    /// ```
    /// use std::{
    ///     net::{Ipv4Addr, TcpListener},
    ///     os::unix::net::UnixStream,
    /// };
    ///
    /// use zocket::{Domain, Socket};
    ///
    /// let (stream, _) = UnixStream::pair()?;
    /// assert_eq!(Socket::new(&stream).domain()?, Domain::UNIX);
    ///
    /// let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
    /// assert_eq!(Socket::new(&listener).domain()?, Domain::INET);
    /// # Ok::<(), std::io::Error>(())
    /// ```
    #[cfg(any(target_os = "linux", target_os = "android"))]
    pub fn domain(&self) -> io::Result<Domain> {
        // SAFETY: The option is a `c_int`.
        unsafe { self.option(libc::SOL_SOCKET, libc::SO_DOMAIN) }.map(Domain::from_raw)
    }

    /// Whether the socket is listening for connections (`SO_ACCEPTCONN`).
    ///
    /// This method is only available on Linux and Android.
    ///
    /// # Errors
    ///
    /// The error of the call. It fails if the file descriptor is not a socket.
    ///
    /// # Example
    ///
    /// ```
    /// use std::net::{Ipv4Addr, TcpListener, TcpStream};
    ///
    /// use zocket::Socket;
    ///
    /// let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
    /// assert!(Socket::new(&listener).is_listening()?);
    ///
    /// let stream = TcpStream::connect(listener.local_addr()?)?;
    /// assert!(!Socket::new(&stream).is_listening()?);
    /// # Ok::<(), std::io::Error>(())
    /// ```
    #[cfg(any(target_os = "linux", target_os = "android"))]
    pub fn is_listening(&self) -> io::Result<bool> {
        // SAFETY: The option is a `c_int`.
        unsafe { self.option::<libc::c_int>(libc::SOL_SOCKET, libc::SO_ACCEPTCONN) }
            .map(|listening| listening != 0)
    }

    /// The socket that this wraps.
    pub const fn get_ref(&self) -> &S {
        &self.0
    }

    /// Unwraps the socket.
    pub fn into_inner(self) -> S {
        self.0
    }
}

impl<S> AsFd for Socket<S>
where
    S: AsFd,
{
    fn as_fd(&self) -> BorrowedFd<'_> {
        self.0.as_fd()
    }
}

impl<S> AsRawFd for Socket<S>
where
    S: AsFd,
{
    fn as_raw_fd(&self) -> RawFd {
        self.as_fd().as_raw_fd()
    }
}
