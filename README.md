# Ferrous Systems Embedded Rust Self-Check

This repo documents my self-check for the [Ferrous Systems Embedded Rust course](https://ferrous-systems.com/training/embedded-rust-individual/). It implements a multi-threaded TCP message queue in Rust, parsing `PUBLISH`/`RETRIEVE` commands in a safe, thread-safe way.

## Overview
- **Parser**: `protocol` crate parses plain-text protocol with custom errors (e.g., `MissingNewline`, `TrailingData`).
- **Server**: `server` crate listens on `127.0.0.1:7878`, handles multiple clients via `Arc<Mutex<VecDeque<String>>>`.
- **Tests**: 11 unit tests for edge cases (e.g., empty payloads, unknown commands).

Built with Rust 1.75+ (edition 2021).

## Structure