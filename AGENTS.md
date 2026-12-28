# AGENTS.md

This file provides guidance to AI coding agents when working with code in this repository.

For contribution conventions — commit-message format, atomic commits, code layout, and
more — follow the guidelines in [`CONTRIBUTING.md`](CONTRIBUTING.md).

## Project Overview

zocket passes file descriptors and credentials over unix sockets. zbus, busd, zlink and zoter each
did that in a way of their own; zocket is the one implementation that they share. Its API:

* `Socket` wraps a socket, borrowed or owned, and the calls on that socket are its methods.
* `Message` is what a socket sends and receives: bytes, and the file descriptors and credentials
  that go along with them.
* `Socket::send` sends a `Message`. On Linux, a message can claim any credentials, and the kernel
  checks whether the sender may. On FreeBSD, it can hold those of the sender alone.
  `Socket::send_to` sends a datagram to an address.
* `Socket::recv` receives a `Message`. `Socket::recv_without_fds` receives one without its file
  descriptors, and on Linux and Android `Socket::set_pass_fds` has a socket refuse them. A Varlink
  service or client that expects none has to do so (zlink).
* `Socket::peer_credentials` tells who is at the other end of a socket.
* `Socket::socket_type` tells the type of a socket, and on Linux and Android `Socket::domain` tells
  its domain and `Socket::is_listening` whether it is listening. busd checks these of the socket
  that systemd passes it.
* `connect_nonblocking` connects to a unix socket without waiting for the listener to accept the
  connection. busd uses it to tell a stale socket file from one that another bus listens on, and
  zruntime to connect its async unix streams.
* `connect_tcp_nonblocking` connects a TCP socket without waiting for the connection to be made.
  zruntime uses it to connect its async TCP streams.

Its API is about sockets alone, as its name says: what isn't goes elsewhere. It is synchronous and
makes each call on the socket as it is: on a non-blocking socket, a call that would block fails with
`WouldBlock`, which the caller waits out, with whatever async runtime it runs on. The crate depends
on libc alone, whose `msghdr` and `cmsghdr` it fills and reads itself, and on windows-sys instead on
Windows, for Winsock. It builds on unix, and on Windows and WASI's preview 2, where it has
`connect_tcp_nonblocking` alone (and `Connection`, which it returns): elsewhere, such as on WASI's
preview 1, which can't make a socket, it builds nothing.

It is a single crate at the repository root — not a workspace.

## Common Development Commands

```bash
# Test suite
cargo test

# Tests on 32-bit Linux, which needs a C library for 32 bits (gcc-multilib on Debian and Ubuntu),
# and on musl: the layout of the control messages differs on each
cargo test --target i686-unknown-linux-gnu
cargo test --target x86_64-unknown-linux-musl

# Format code (requires nightly)
cargo +nightly fmt --all

# Lint with clippy
cargo clippy --all-targets -- -D warnings

# Tests on WASI's preview 2, under wasmtime, which lends them the network of its host
CARGO_TARGET_WASM32_WASIP2_RUNNER="wasmtime run -S inherit-network" \
    cargo test --target wasm32-wasip2

# Lint the builds for the other platforms, as CI does: each passes flags of its own to the calls,
# and tells the credentials of a peer its own way. On Windows and WASI's preview 2, the crate builds
# its TCP connect alone, and on WASI's preview 1, nothing.
for target in i686-unknown-linux-gnu x86_64-unknown-linux-musl aarch64-linux-android \
    x86_64-apple-darwin aarch64-apple-ios x86_64-unknown-freebsd x86_64-unknown-netbsd \
    x86_64-unknown-illumos x86_64-pc-solaris x86_64-unknown-redox x86_64-unknown-fuchsia \
    x86_64-pc-windows-gnu wasm32-wasip2 wasm32-wasip1; do
    cargo clippy --all-targets --target "$target" -- -D warnings
done

# Lint the builds for the platforms that rustup has no std for, with one built from source (needs
# nightly, with its rust-src and clippy components)
for target in x86_64-unknown-openbsd x86_64-unknown-dragonfly x86_64-unknown-haiku; do
    cargo +nightly clippy -Z build-std --all-targets --target "$target" -- -D warnings
done

# Documentation, which differs between the platforms that docs.rs builds it for
cargo doc
cargo doc --target x86_64-apple-darwin
cargo doc --target x86_64-unknown-freebsd
cargo doc --target x86_64-pc-windows-msvc
```

## Architecture Overview

```
src/
├── lib.rs                 # Re-exports the API below; the README is the crate docs on unix
├── not-unix.md            # The crate docs on Windows and WASI's preview 2
├── socket.rs              # Socket, which wraps a socket: the calls on a socket are its methods
├── message.rs             # Message: bytes, and what goes along with them, sent or received
├── recv.rs                # A read of a Message
├── send.rs                # A write of a Message
├── room.rs                # [Apple, NetBSD] Wait for space to send file descriptors
├── control.rs             # Outgoing and Incoming, the control messages of a send and of a read:
│                          # their buffer, and the flags of the calls (the unsafe code of CMSG_*)
├── credentials.rs         # [Linux, Android] Credentials, which go along with a message
├── peer.rs                # PeerCredentials, which each platform tells its own way
├── options.rs             # SocketType and, on Linux and Android, Domain: what the options of a
│                          # socket tell; Socket::option and Socket::set_option, which read and
│                          # set one
├── ids.rs                 # Uid, Gid and Pid, the IDs of users, groups and processes that the
│                          # credentials hold
├── connect/mod.rs         # connect_nonblocking, connect_tcp_nonblocking and Connection: a
│                          # connection that waits for no listener, or over TCP for no round trip
├── connect/posix.rs       # [unix, WASI] StreamSocket, which connects through the C library
├── connect/windows.rs     # [Windows] StreamSocket, which connects through Winsock; std starts it
├── address.rs             # Address: one of std's addresses as the calls of the platform take it,
│                          # such as a sockaddr_un
├── tests/mod.rs           # The unit tests, on sockets of the test process
├── tests/tcp.rs           # Those of connect_tcp_nonblocking, on every platform that has it
├── tests/unix/mod.rs      # [unix] Those of unix sockets: their reads and writes
├── tests/unix/connect.rs  # Those of connect_nonblocking
├── tests/unix/message.rs  # Those of what a Message holds
├── tests/unix/options.rs  # Those of the options of a socket
├── tests/unix/peer.rs     # Those of the credentials of a peer, on the platforms that tell them
└── tests/unix/room.rs     # Those of sends of FDs that wait for room in the socket
tests/control_truncated.rs # [Linux, Android, Apple, FreeBSD] A read of FDs beyond the limit of
                           # open FDs of the process
tests/pidfd.rs             # [Linux] The sender's pidfd, which SO_PASSPIDFD passes along, is closed
tests/without_fds.rs       # [unix] A read without FDs leaves none of those that came along open
tests/winsock.rs           # [Windows] Winsock is started for the first socket of the process
```

A `Message` to send borrows its bytes and its FDs. A received one owns its FDs and borrows its bytes
from the buffer that they were read into. `Socket::recv` takes this buffer as an argument: zbus,
busd and zlink read into buffers of their own. These can hold the start of a message already, so a
buffer in the `Socket` would cost a copy with each read. The three also wrap a reference to the
stream of their async runtime in a `Socket` for each call. So no `Socket` lasts long enough to keep
a buffer.

A read has room for the control messages of `Message::MAX_FDS` FDs, and, on Linux, for those of
credentials and pidfds too. A message takes no more FDs than that, so a read never drops FDs for
want of room.

A read without FDs (`Socket::recv_without_fds`) has room on Linux and Android for the credentials
alone, which has the kernel close the FDs rather than give them to the process, but where the socket
doesn't ask for credentials: the kernel then puts a few FDs in their room. Elsewhere it has the room
of any read, as not every kernel closes the FDs that a read has no room for. It closes whatever FDs
it takes, and `Message::is_control_truncated` then tells so. The kernel sets that flag too where it
drops other control data for want of room, so the flag doesn't tell alone that the peer sent FDs.
On Linux, it writes a timestamp (`SO_TIMESTAMP` and the like, which datagram and seqpacket sockets
get) before the credentials, so that the timestamp takes their room and the credentials are dropped,
and a pidfd after them, so that the pidfd is dropped.
Each FD that a read hands out is close-on-exec: `MSG_CMSG_CLOEXEC` makes it so where the platform
has it, and `fcntl` otherwise, right after the read. Where the kernel drops some of the FDs, as
Linux does those beyond the limit of open FDs of the process, a read hands out those before the
first that it dropped, closes the rest, and `Message::is_control_truncated` tells so: the FDs that
it hands out are always the first of those that were sent. FreeBSD and Apple's platforms fail such a
read instead, and the next read takes its bytes, without the FDs.

A send passes `MSG_NOSIGNAL` where the platform has it, so that a send to a peer that is gone fails
with `EPIPE` rather than raise `SIGPIPE`. `Socket::send` sends a message of bytes alone, in one
buffer at most, with `send(2)`. That costs the kernel less than `sendmsg(2)`: it copies in no
message header and no array of buffers. `Socket::send_to` always uses `sendmsg(2)`, whose message
header holds the address. A message of bytes alone goes over a socket of any domain. zbus sends such
messages over its TCP sockets for that flag. So nothing in a send may take the socket for a unix
one.

DragonFly's kernel takes only the first control message of a send, and drops the rest without an
error. So a send of both FDs and credentials fails there, before it sends anything.

On Linux, a read on a unix stream socket whose peer closed with bytes of ours unread fails with
`ECONNRESET` once it has read what the peer sent. `Socket::recv` takes this for the end of the
input. The reset of a TCP connection can lose bytes that the peer sent, so there `Socket::recv`
fails with the error.

`connect_nonblocking` makes its socket as std makes its own, close-on-exec and with `SO_NOSIGPIPE`
set where std sets it, and hands out a connection that the platform leaves under way (`EINPROGRESS`)
for the caller to wait out, as it does a send that would block, and says so
(`Connection::under_way`): asking the socket for its peer afterwards can't tell such a connection
from one that was made, as one that was made may have ended already, its peer gone.
`connect_tcp_nonblocking` makes its socket the same way, and on Windows as std makes its own:
through `WSASocketW`, as a handle that no child process inherits. Winsock has to be started before a
socket is made, and std starts it once, as it makes its first socket: `WSAStartup` is unsafe to call
from two threads at once on Wine, so std alone may call it, and zocket has it do so by making a
socket of std's own before its first, as mio does.

The kernels of Apple's platforms and NetBSD fail a send with `EMSGSIZE` if its control data takes
more room than a stream socket has left, even on a blocking socket. A send of FDs then waits for
room itself (`room.rs`), or fails with `WouldBlock` on a non-blocking socket. It sleeps and tries
again rather than `poll` for `POLLOUT`: on Apple's platforms, a unix socket never turns writable if
the receive buffer of its peer is smaller than its own low-water mark (`SO_SNDLOWAT`). It tries for
the last time when the write timeout of the socket (`SO_SNDTIMEO`) is over, and then fails with
`WouldBlock` too. That try can take longer than the timeout: once there is room for the control
data, the kernel itself waits for room for the bytes, and starts the timeout again each time that
the peer reads. If the control data is at least as large as the low-water mark, the send returns the
`EMSGSIZE` of the kernel without another try: that one could find room for the control data alone,
and the kernel would then send the FDs without any bytes. The mark is 2048 bytes or more, unless the
program lowers it or makes the send buffer smaller.

Each test under `tests/` lowers the limit of open FDs of its process, counts the FDs that the
process has open, or makes the first socket of its process, so it is the only one of its file: each
file is a binary of its own, which runs in a process of its own.

## Development Guidelines

- **MSRV**: 1.88.0, the lowest of those of zbus, busd, zlink, zoter and zruntime.
- **Commit emoji**: copy the emoji that starts a commit message byte for byte from gimoji's
  [`emojis.json`](https://raw.githubusercontent.com/zeenix/gimoji/refs/heads/main/emojis.json)
  rather than typing it: some end with an invisible variation selector (U+FE0F), and commitlint
  fails CI where the summary line doesn't start with one of them, byte for byte.
- **Changelog**: `CHANGELOG.md` is managed by [release-plz] — do **not** hand-edit it. Write a
  good commit message and release-plz will generate the entry at release time.
- **Changelog-skip trailer**: end a commit message with a `Changelog: skip` git trailer to keep it
  out of the user-facing changelog (use for AI-workflow artifacts such as design docs and
  implementation plans).
- **Line length**: 100 chars, in code and docs alike.
- **API**: about sockets alone. Anything else goes elsewhere, or the crate's name goes with it.
- **`unsafe`**: each block as small as it can be, with a `// SAFETY:` comment on why what it needs
  holds. The control messages are written and read in `control.rs` alone.
- **Cross-platform**: CI runs the tests on Linux (glibc on 64 and 32 bits, and musl), macOS,
  FreeBSD, Windows and WASI's preview 2, and lints the builds for the other unix platforms, which
  nothing runs: check a change to what one of those does against its kernel's sources or manual
  pages.
- **Dependencies**: libc alone, and windows-sys on Windows; the crate is meant to be pulled in by
  zbus, busd, zlink, zoter and zruntime.

[release-plz]: https://release-plz.ieni.dev/
