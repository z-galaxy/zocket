# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## 0.2.0 - 2026-12-10

### 💥 Breaking
- Hold the IDs in credentials as `Uid`, `Gid` and `Pid`, not `u32`.

## 0.1.0 - 2026-12-09

### ✨ Added
- Add peer_credentials, to tell who is at the other end of a socket.
- Add recvmsg and sendmsg, to pass file descriptors and credentials.
