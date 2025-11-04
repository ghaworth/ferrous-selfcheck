# Ferrous Systems Embedded Rust Self-Check

This repo documents my self-check for the [Ferrous Systems Embedded Rust course](https://ferrous-systems.com/training/embedded-rust-individual/).

## Overview
- **Parser**: `protocol` crate with 11 unit tests.
- **Server**: `server` crate with thread-safe `Arc<Mutex<VecDeque<String>>>`.

## Run
```bash
cargo test -p protocol
cargo run --bin server
echo "PUBLISH hello" | nc 127.0.0.1 7878
echo "RETRIEVE" | nc 127.0.0.1 7878
