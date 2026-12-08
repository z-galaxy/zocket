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

Pass file descriptors and credentials over unix sockets.

A process can pass another the file descriptors that it has open, of files, pipes, sockets and the
like, and tell it who it is, along with the bytes that it writes to a unix socket between them: in
the control messages of `sendmsg(2)` and `recvmsg(2)`, for which std has no stable API.

zocket builds on unix only: elsewhere, it builds nothing.
