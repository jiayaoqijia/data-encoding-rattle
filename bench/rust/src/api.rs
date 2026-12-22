// Copyright 2026 The data-encoding-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The calls that the benchmark times, written for the Rust crate `data-encoding` 2.11.1.

use data_encoding::{Encoding, BASE32, BASE64, HEXLOWER};

pub fn encoding(n: usize) -> Encoding {
    match n {
        0 => HEXLOWER.clone(),
        1 => BASE32.clone(),
        _ => BASE64.clone(),
    }
}

pub fn encode(e: &Encoding, data: &[u8]) -> usize {
    e.encode(data).len()
}

pub fn text(e: &Encoding, data: &[u8]) -> Vec<u8> {
    e.encode(data).into_bytes()
}

pub fn decode(e: &Encoding, text: &[u8]) -> usize {
    e.decode(text).map(|v| v.len()).unwrap_or(0)
}
