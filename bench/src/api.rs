// Copyright 2026 The data-encoding-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The calls that the benchmark times, written for this port. rust/src/api.rs has them for the Rust crate.

use data_encoding::{Encoding, BASE32, BASE64, HEXLOWER};

pub fn encoding(n: usize) -> Encoding {
    match n {
        0 => HEXLOWER,
        1 => BASE32,
        _ => BASE64,
    }
}

pub fn encode(e: &Encoding, data: &[u8]) -> usize {
    if data.len() >= 1 << 40 {
        return 0;
    }
    e.encode(data).len()
}

pub fn text(e: &Encoding, data: &[u8]) -> Vec<u8> {
    if data.len() >= 1 << 40 {
        return Vec::new();
    }
    e.encode(data).into_bytes()
}

pub fn decode(e: &Encoding, text: &[u8]) -> usize {
    if text.len() >= 1 << 40 {
        return 0;
    }
    match e.decode(text) {
        Ok(v) => v.len(),
        Err(_) => 0,
    }
}
