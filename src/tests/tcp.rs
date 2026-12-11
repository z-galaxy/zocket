//! Connections of TCP sockets that don't wait to be made.

use std::{
    io::{self, Read, Write},
    net::{IpAddr, Ipv4Addr, Ipv6Addr, TcpListener, TcpStream},
    os::fd::AsRawFd,
};

use crate::connect_tcp_nonblocking;

/// A connection goes to the listener at its address, over IPv4 and IPv6 alike, without the
/// listener accepting it, on a socket that is non-blocking. On unix platforms, the socket is
/// close-on-exec, and has `SO_NOSIGPIPE` set where std sets it on its sockets.
#[test]
fn a_connection_goes_to_the_listener() {
    for ip in [
        IpAddr::from(Ipv4Addr::LOCALHOST),
        IpAddr::from(Ipv6Addr::LOCALHOST),
    ] {
        // The listener is std's, so where it can't bind to the loopback address of IPv6, it is the
        // system that has no IPv6, as a container may not, and there is nothing to test.
        let listener = match TcpListener::bind((ip, 0)) {
            Ok(listener) => listener,
            Err(_) if ip.is_ipv6() => continue,
            Err(e) => panic!("{e}"),
        };
        let address = listener.local_addr().unwrap();

        let connection = connect_tcp_nonblocking(&address).unwrap();
        let mut client = connection.stream;
        if connection.under_way {
            assert!(wait_out(&client));
        }
        assert!(client.take_error().unwrap().is_none());
        assert_eq!(client.peer_addr().unwrap(), address);
        // Nothing has come for a read, which doesn't wait for it.
        let error = client.read(&mut [0; 1]).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::WouldBlock);
        #[cfg(unix)]
        assert!(super::is_cloexec(&client));
        #[cfg(any(
            target_vendor = "apple",
            target_os = "freebsd",
            target_os = "netbsd",
            target_os = "dragonfly"
        ))]
        assert!(super::has_nosigpipe(&client));

        let (mut server, peer) = listener.accept().unwrap();
        assert_eq!(peer, client.local_addr().unwrap());
        client.write_all(b"hello").unwrap();
        let mut buffer = [0; 5];
        server.read_exact(&mut buffer).unwrap();
        assert_eq!(&buffer, b"hello");
    }
}

/// A connection to a port that no one listens on is refused, at once or once it is under way:
/// once the stream is reported writable or, as `poll(2)` reports it on some platforms, hung up.
#[test]
fn a_port_that_no_one_listens_on_refuses_connections() {
    // A listener that goes leaves its port to no one.
    let address = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
        .unwrap()
        .local_addr()
        .unwrap();

    let error = match connect_tcp_nonblocking(&address) {
        Ok(connection) => {
            assert!(connection.under_way);
            wait_out(&connection.stream);
            connection.stream.take_error().unwrap().unwrap()
        }
        Err(e) => e,
    };
    assert_eq!(error.kind(), io::ErrorKind::ConnectionRefused);
}

/// Waits for the connection of `stream`, which is under way, to be made or to fail, and tells
/// whether the stream was reported writable for it, rather than hung up.
fn wait_out(stream: &TcpStream) -> bool {
    let mut pollfd = libc::pollfd {
        fd: stream.as_raw_fd(),
        events: libc::POLLOUT,
        revents: 0,
    };
    // SAFETY: The call reads the one `pollfd` that it is told of, and writes its `revents`, and
    // `stream` stays open for as long as the call lasts.
    let ret = unsafe { libc::poll(&mut pollfd, 1, TIMEOUT_SECS * 1000) };
    assert!(ret >= 0, "{}", io::Error::last_os_error());
    assert_eq!(ret, 1, "the connection was under way for {TIMEOUT_SECS}s");
    let writable = pollfd.revents & libc::POLLOUT != 0;
    let hung_up = pollfd.revents & libc::POLLHUP != 0;
    assert!(writable || hung_up, "{:#x}", pollfd.revents);

    writable
}

/// How long a connection may be under way before a test fails.
const TIMEOUT_SECS: i32 = 30;
