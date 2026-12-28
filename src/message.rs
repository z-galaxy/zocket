//! A message to send: bytes, and what goes along with them.

use std::{borrow::Cow, io::IoSlice, os::fd::BorrowedFd};

#[cfg(any(target_os = "linux", target_os = "android"))]
use crate::Credentials;

/// A message to send over a socket: bytes, and what goes along with them.
///
/// [`Socket::send`] and [`Socket::send_to`] send it. Only a unix socket passes anything along with
/// the bytes. A message of bytes alone goes over a socket of any domain, such as a TCP one.
///
/// # Example
///
/// ```
/// use std::os::fd::AsFd;
///
/// use zocket::Message;
///
/// let (reader, writer) = std::io::pipe()?;
/// let fds = [reader.as_fd(), writer.as_fd()];
///
/// let message = Message::new(b"hello").with_fds(&fds);
/// assert_eq!(&*message.bytes(), b"hello");
/// assert_eq!(message.fds().len(), 2);
/// # Ok::<(), std::io::Error>(())
/// ```
///
/// [`Socket::send`]: crate::Socket::send
/// [`Socket::send_to`]: crate::Socket::send_to
#[derive(Debug)]
#[must_use = "a `Message` does nothing until it is sent"]
pub struct Message<'a> {
    pub(crate) bytes: Bytes<'a>,
    fds: &'a [BorrowedFd<'a>],
    #[cfg(any(target_os = "linux", target_os = "android"))]
    credentials: Option<Credentials>,
    #[cfg(any(target_os = "freebsd", target_os = "dragonfly"))]
    own_credentials: bool,
}

impl<'a> Message<'a> {
    /// The most file descriptors that a message takes. A read has room for as many.
    ///
    /// Linux itself passes no more than 253 along with a message.
    pub const MAX_FDS: usize = 1024;

    /// A message of `bytes`, with nothing along with them.
    pub const fn new(bytes: &'a [u8]) -> Self {
        Self::of(Bytes::One(bytes))
    }

    /// A message of the bytes of `buffers`, in order, with nothing along with them.
    pub const fn vectored(buffers: &'a [IoSlice<'a>]) -> Self {
        Self::of(Bytes::Many(buffers))
    }

    /// Passes the file descriptors `fds` along with the bytes, in order.
    ///
    /// This replaces the file descriptors that the message has already.
    ///
    /// The receiver gets file descriptors of its own. They refer to the same open files.
    ///
    /// The send fails with an [`io::ErrorKind::InvalidInput`] error if `fds` are more than
    /// [`MAX_FDS`](Self::MAX_FDS).
    ///
    /// [`io::ErrorKind::InvalidInput`]: std::io::ErrorKind::InvalidInput
    pub fn with_fds(mut self, fds: &'a [BorrowedFd<'a>]) -> Self {
        self.fds = fds;

        self
    }

    /// Passes `credentials` along with the bytes.
    ///
    /// The receiver gets credentials only if its socket receives them (see
    /// [`Socket::set_pass_credentials`]). It then gets those of the sender with each message that
    /// has none. So a process passes credentials to claim others than its own, such as those of a
    /// process that it acts for. The kernel lets it do so if it is privileged enough.
    ///
    /// A stream socket may take only some of the bytes, and passes the credentials along with those
    /// alone. So the rest of the bytes needs them too.
    ///
    /// The send fails with an [`io::ErrorKind::PermissionDenied`] error if the process may not
    /// claim `credentials`. It fails with an [`io::ErrorKind::InvalidInput`] error if they have no
    /// process ID.
    ///
    /// This method is only available on Linux and Android.
    ///
    /// [`Socket::set_pass_credentials`]: crate::Socket::set_pass_credentials
    /// [`io::ErrorKind::PermissionDenied`]: std::io::ErrorKind::PermissionDenied
    /// [`io::ErrorKind::InvalidInput`]: std::io::ErrorKind::InvalidInput
    #[cfg(any(target_os = "linux", target_os = "android"))]
    pub fn with_credentials(mut self, credentials: Credentials) -> Self {
        self.credentials = Some(credentials);

        self
    }

    /// Passes the credentials of the process along with the bytes.
    ///
    /// The kernel attaches them to the bytes (`SCM_CREDS`). This is for a receiver that
    /// authenticates its peers by the credentials of their messages, such as the D-Bus daemon.
    ///
    /// DragonFly passes no file descriptors along with credentials. There, the send of a message
    /// with both fails with an [`io::ErrorKind::InvalidInput`] error.
    ///
    /// This method is only available on FreeBSD and DragonFly.
    ///
    /// [`io::ErrorKind::InvalidInput`]: std::io::ErrorKind::InvalidInput
    #[cfg(any(target_os = "freebsd", target_os = "dragonfly"))]
    pub fn with_own_credentials(mut self) -> Self {
        self.own_credentials = true;

        self
    }

    /// The bytes.
    ///
    /// Those of a [`vectored`](Self::vectored) message are copied out of its buffers. Those of any
    /// other message are borrowed.
    pub fn bytes(&self) -> Cow<'a, [u8]> {
        match self.bytes {
            Bytes::One(bytes) => Cow::Borrowed(bytes),
            Bytes::Many(buffers) => buffers
                .iter()
                .flat_map(|buffer| buffer.iter().copied())
                .collect(),
        }
    }

    /// The file descriptors that go along with the bytes, in order.
    pub const fn fds(&self) -> &[BorrowedFd<'_>] {
        self.fds
    }

    /// The credentials that [`with_credentials`](Self::with_credentials) set, if any.
    ///
    /// This method is only available on Linux and Android.
    #[cfg(any(target_os = "linux", target_os = "android"))]
    pub const fn credentials(&self) -> Option<Credentials> {
        self.credentials
    }

    /// Whether [`with_own_credentials`](Self::with_own_credentials) has the credentials of the
    /// process go along with the bytes.
    ///
    /// This method is only available on FreeBSD and DragonFly.
    #[cfg(any(target_os = "freebsd", target_os = "dragonfly"))]
    pub const fn has_own_credentials(&self) -> bool {
        self.own_credentials
    }

    /// A message of `bytes`, with nothing along with them.
    const fn of(bytes: Bytes<'a>) -> Self {
        Self {
            bytes,
            fds: &[],
            #[cfg(any(target_os = "linux", target_os = "android"))]
            credentials: None,
            #[cfg(any(target_os = "freebsd", target_os = "dragonfly"))]
            own_credentials: false,
        }
    }
}

/// The bytes of a message.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Bytes<'a> {
    /// Those of one buffer.
    One(&'a [u8]),
    /// Those of several buffers, in order.
    Many(&'a [IoSlice<'a>]),
}
