// Copyright 2026 The data-encoding-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times encoding and decoding. This file also compiles against the Rust crate `data-encoding`, with which it
// compares, through rust/src/api.rs: see README.md.

use crate::api;
use std::hint::black_box;
use std::time::Instant;

fn random(len: usize) -> Vec<u8> {
    let mut data: Vec<u8> = Vec::new();
    let mut state: u64 = 20261223;
    for _ in 0..len {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        data.push((state >> 56) as u8);
    }
    data
}

// `len` is that of the bytes, also for decoding. `best` is the time of all rounds together.
fn report(name: &str, size: &str, best: u64, len: usize, rounds: usize) {
    let tenths = best * 10 / rounds as u64;
    let speed = (len * rounds) as u64 * 1000 / best;
    println!("{:<16} {:<10} {:>9}.{} ns {:>5} MB/s", name, size, tenths / 10, tenths % 10, speed);
}

const RUNS: usize = 9;

pub fn all() {
    let warm = api::encoding(2);
    let data = random(1000);
    let start = Instant::now();
    while start.elapsed().as_millis() < 500 {
        black_box(api::encode(&warm, black_box(&data)));
    }
    for (n, name_e, name_d) in [(0, "hex encode", "hex decode"), (1, "base32 encode", "base32 decode"), (2, "base64 encode", "base64 decode")] {
        let e = api::encoding(n);
        for (size, len) in [("16 bytes", 16), ("1000 bytes", 1000), ("64 KiB", 65536)] {
            let data = random(len);
            let text = api::text(&e, &data);
            let rounds = 4000000 / (len + 64);
            let mut best = u64::MAX;
            for _ in 0..RUNS {
                let start = Instant::now();
                for _ in 0..rounds {
                    black_box(api::encode(&e, black_box(&data)));
                }
                best = best.min(start.elapsed().as_nanos() as u64);
            }
            report(name_e, size, best, len, rounds);
            let mut best = u64::MAX;
            for _ in 0..RUNS {
                let start = Instant::now();
                for _ in 0..rounds {
                    black_box(api::decode(&e, black_box(&text)));
                }
                best = best.min(start.elapsed().as_nanos() as u64);
            }
            report(name_d, size, best, len, rounds);
        }
    }
}
