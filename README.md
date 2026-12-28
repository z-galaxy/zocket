<p align="center">
  <a href="https://github.com/z-galaxy/zocket/actions/workflows/rust.yml">
    <img alt="CI Pipeline Status" src="https://github.com/z-galaxy/zocket/actions/workflows/rust.yml/badge.svg">
  </a>
  <a href="https://docs.rs/zocket/">
    <img alt="API Documentation" src="https://docs.rs/zocket/badge.svg">
  </a>
  <a href="https://crates.io/crates/zocket">
    <img alt="crates.io" src="https://img.shields.io/crates/v/zocket">
  </a>
</p>

<h1 align="center">zocket</h1>

Pass file descriptors and credentials over unix sockets, and connect sockets without blocking.

A process can pass another the file descriptors that it has open, of files, pipes, sockets and the
like, and tell it who it is, along with the bytes that it writes to a unix socket between them: in
the control messages of `sendmsg(2)` and `recvmsg(2)`, for which std has no stable API. zocket
makes these calls on std's types. They are safe functions, or methods of a [`Socket`] that wraps the
socket:

* [`Socket::recv`] reads bytes from a socket, with the file descriptors that came along, and tells
  whether the kernel dropped any of them. [`Socket::recv_without_fds`] reads the bytes and discards
  the file descriptors that come along, for a socket that expects none.
* [`Socket::send`] sends a [`Message`]: bytes, and the file descriptors and credentials that go
  along with them. [`Socket::send_to`] sends one to the socket at an address, such as that of a
  service manager.
* [`Socket::peer_credentials`] tells who is at the other end of a socket: the user, the group and
  the process.
* [`Socket::socket_type`] tells the type of a socket. On Linux and Android, [`Socket::domain`] tells
  its domain, and [`Socket::is_listening`] whether it is listening. These check a socket that
  another process passes, such as a service manager.
* On Linux and Android, [`Socket::set_pass_fds`] has a socket refuse the file descriptors that its
  peer sends it.
* [`connect_nonblocking`] connects a new non-blocking socket to a unix socket, without waiting for
  the listener to accept the connection, so a listener that has stopped accepting can't block the
  caller.
* [`connect_tcp_nonblocking`] connects a new non-blocking TCP socket to an address, without waiting
  for the connection to be made, which takes a round trip to the peer.

A call waits only as long as the socket does: on a non-blocking socket, it fails with
[`WouldBlock`] if the socket isn't ready, and it is for the caller to wait until it is, with
whatever async runtime it runs on, if any.

zocket builds on unix, and on Windows and WASI's preview 2, where it has [`connect_tcp_nonblocking`]
alone: elsewhere, it builds nothing.

## Example

```rust
use std::os::{fd::AsFd, unix::net::UnixStream};

use zocket::{Message, Socket};

let (client, server) = UnixStream::pair()?;
let (pipe, _) = std::io::pipe()?;

let fds = [pipe.as_fd()];
let sent = Socket::new(&client).send(&Message::new(b"hello").with_fds(&fds))?;
assert_eq!(sent, 5);

let mut buffer = [0; 16];
let received = Socket::new(&server).recv(&mut buffer)?;
assert_eq!(&buffer[..received.len], b"hello");
assert_eq!(received.fds.len(), 1);
# Ok::<(), std::io::Error>(())
```

[`Socket`]: https://docs.rs/zocket/latest/zocket/struct.Socket.html
[`Socket::recv`]: https://docs.rs/zocket/latest/zocket/struct.Socket.html#method.recv
[`Socket::recv_without_fds`]:
    https://docs.rs/zocket/latest/zocket/struct.Socket.html#method.recv_without_fds
[`Socket::send`]: https://docs.rs/zocket/latest/zocket/struct.Socket.html#method.send
[`Message`]: https://docs.rs/zocket/latest/zocket/struct.Message.html
[`Socket::send_to`]: https://docs.rs/zocket/latest/zocket/struct.Socket.html#method.send_to
[`Socket::peer_credentials`]:
    https://docs.rs/zocket/latest/zocket/struct.Socket.html#method.peer_credentials
[`Socket::socket_type`]: https://docs.rs/zocket/latest/zocket/struct.Socket.html#method.socket_type
[`Socket::domain`]: https://docs.rs/zocket/latest/zocket/struct.Socket.html#method.domain
[`Socket::is_listening`]:
    https://docs.rs/zocket/latest/zocket/struct.Socket.html#method.is_listening
[`Socket::set_pass_fds`]:
    https://docs.rs/zocket/latest/zocket/struct.Socket.html#method.set_pass_fds
[`connect_nonblocking`]: https://docs.rs/zocket/latest/zocket/fn.connect_nonblocking.html
[`connect_tcp_nonblocking`]: https://docs.rs/zocket/latest/zocket/fn.connect_tcp_nonblocking.html
[`WouldBlock`]: https://doc.rust-lang.org/std/io/enum.ErrorKind.html#variant.WouldBlock
