//! The credentials that go along with messages on Linux and Android.

use crate::{Gid, Pid, Uid};

/// The credentials of a process, as they go along with a message over a unix socket on Linux and
/// Android: see [`Received::credentials`](crate::Received::credentials) and
/// [`sendmsg_with_credentials`](crate::sendmsg_with_credentials).
///
/// This type is only available on Linux and Android.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Credentials {
    /// The ID of the process, if it has one in the PID namespace of the receiver.
    pub pid: Option<Pid>,
    /// The ID of the user.
    pub uid: Uid,
    /// The ID of the group.
    pub gid: Gid,
}
