// Copyright 2026 The data-encoding-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Writes test cases with the answers of the Rust crate `data-encoding` 2.11.1, one a line:
//
//     KIND ENC INPUT|ANSWER
//
// ENC is the number of an encoding: 0 to 15 are the constants, in the order of `ENCODINGS` below, and 16 to 23
// are made with `Specification`, as `CUSTOM` says. INPUT is hexadecimal, `-` for nothing. KIND and ANSWER are
//
//     e  encode INPUT                 0 0 OUT          OUT is the text, in hexadecimal
//     a  encode_append INPUT to "ab"  0 0 OUT
//     d  decode INPUT                 0 0 OUT, or K P -   K is 1 Length, 2 Symbol, 3 Trailing, 4 Padding; P the position
//     l  the lengths for len INPUT    E S D             encode_len, then 0 and decode_len, or K and the position
//     c  interpret_byte of INPUT      K V               0 and the value of a symbol, 1 padding, 2 ignored, 3 invalid
//     i  bit_width and is_canonical   B C
//
// The first argument names the file to write. A second, a seed, changes the random cases.

use data_encoding::{BitOrder, Character, DecodeKind, Encoding, Specification};
use std::fmt::Write as _;
use std::io::Write as _;

const ENCODINGS: [&Encoding; 16] = [
    &data_encoding::HEXLOWER,
    &data_encoding::HEXLOWER_PERMISSIVE,
    &data_encoding::HEXUPPER,
    &data_encoding::HEXUPPER_PERMISSIVE,
    &data_encoding::BASE32,
    &data_encoding::BASE32_NOPAD,
    &data_encoding::BASE32_NOPAD_NOCASE,
    &data_encoding::BASE32_NOPAD_VISUAL,
    &data_encoding::BASE32HEX,
    &data_encoding::BASE32HEX_NOPAD,
    &data_encoding::BASE32_DNSSEC,
    &data_encoding::BASE32_DNSCURVE,
    &data_encoding::BASE64,
    &data_encoding::BASE64_NOPAD,
    &data_encoding::BASE64URL,
    &data_encoding::BASE64URL_NOPAD,
];

// Symbols, the order (true for the most significant bit first), the padding and whether trailing bits are checked.
const CUSTOM: [(&str, bool, Option<char>, bool); 8] = [
    ("01", true, None, true),
    ("0123", false, None, true),
    ("01234567", true, Some('='), true),
    ("01234567", false, None, false),
    ("ABCDEFGHIJKLMNOPQRSTUVWXYZ234567", false, Some('='), true),
    ("ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/", false, None, false),
    ("abcdefghijklmnopqrstuvwxyz012345", true, Some('#'), false),
    ("0123456789abcdef", false, None, true),
];

fn custom(i: usize) -> Encoding {
    let (symbols, msb, pad, ctb) = CUSTOM[i];
    let mut spec = Specification::new();
    spec.symbols.push_str(symbols);
    spec.bit_order = if msb { BitOrder::MostSignificantFirst } else { BitOrder::LeastSignificantFirst };
    spec.padding = pad;
    spec.check_trailing_bits = ctb;
    spec.encoding().unwrap()
}

fn hex(bytes: &[u8]) -> String {
    if bytes.is_empty() {
        return "-".to_string();
    }
    let mut s = String::new();
    for b in bytes {
        write!(s, "{:02x}", b).unwrap();
    }
    s
}

fn kind(k: DecodeKind) -> usize {
    match k {
        DecodeKind::Length => 1,
        DecodeKind::Symbol => 2,
        DecodeKind::Trailing => 3,
        DecodeKind::Padding => 4,
    }
}

// A small generator, so that the cases don't depend on another crate.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let x = self.0;
        (x ^ (x >> 29)).wrapping_mul(0xbf58476d1ce4e5b9) >> 11
    }

    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
}

// A text that is mostly symbols, sometimes with padding, sometimes with a wrong character.
fn text(r: &mut Rng, e: &Encoding, len: usize) -> Vec<u8> {
    let spec = e.specification();
    let symbols = spec.symbols.as_bytes().to_vec();
    let pad = spec.padding.map(|c| c as u8);
    let mut t: Vec<u8> = (0..len).map(|_| symbols[r.below(symbols.len())]).collect();
    match r.below(8) {
        0 if len > 0 => {
            let at = r.below(len);
            t[at] = r.below(256) as u8;
        }
        1 | 2 => {
            if let Some(p) = pad {
                let n = r.below(len.min(8) + 1);
                for i in 0..n {
                    t[len - 1 - i] = p;
                }
            }
        }
        3 if len > 0 => {
            if let Some(p) = pad {
                let at = r.below(len);
                t[at] = p;
            }
        }
        _ => {}
    }
    t
}

fn answer_decode(e: &Encoding, input: &[u8]) -> String {
    match e.decode(input) {
        Ok(v) => format!("0 0 {}", hex(&v)),
        Err(x) => format!("{} {} -", kind(x.kind), x.position),
    }
}

fn main() {
    let path = std::env::args().nth(1).expect("name the file to write");
    let seed: u64 = std::env::args().nth(2).and_then(|s| s.parse().ok()).unwrap_or(1);
    let mut r = Rng(seed);
    if let Some(dir) = std::path::Path::new(&path).parent() {
        std::fs::create_dir_all(dir).unwrap();
    }
    let mut out = std::io::BufWriter::new(std::fs::File::create(&path).unwrap());
    let all: Vec<Encoding> = ENCODINGS.iter().map(|e| (*e).clone()).chain((0..CUSTOM.len()).map(custom)).collect();
    for (n, e) in all.iter().enumerate() {
        writeln!(out, "i {} -|{} {}", n, e.bit_width(), e.is_canonical() as usize).unwrap();
        for b in 0..256usize {
            let c = match e.interpret_byte(b as u8) {
                Character::Symbol { value } => format!("0 {}", value),
                Character::Padding => "1 0".to_string(),
                Character::Ignored => "2 0".to_string(),
                Character::Invalid => "3 0".to_string(),
            };
            writeln!(out, "c {} {:02x}|{}", n, b, c).unwrap();
        }
        for len in 0..200usize {
            let x: Vec<u8> = vec![0; len];
            let d = match e.decode_len(len) {
                Ok(d) => format!("0 {}", d),
                Err(x) => format!("{} {}", kind(x.kind), x.position),
            };
            writeln!(out, "l {} {}|{} {}", n, hex(&x), e.encode_len(len), d).unwrap();
        }
        for round in 0..3000usize {
            let len = if round < 64 { round } else { r.below(80) };
            let x: Vec<u8> = (0..len).map(|_| r.next() as u8).collect();
            let s = e.encode(&x);
            writeln!(out, "e {} {}|0 0 {}", n, hex(&x), hex(s.as_bytes())).unwrap();
            if round % 8 == 0 {
                let mut a = String::from("ab");
                e.encode_append(&x, &mut a);
                writeln!(out, "a {} {}|0 0 {}", n, hex(&x), hex(a.as_bytes())).unwrap();
            }
            writeln!(out, "d {} {}|{}", n, hex(s.as_bytes()), answer_decode(e, s.as_bytes())).unwrap();
            let tlen = if round < 128 { round % 32 } else { r.below(64) };
            let t = text(&mut r, e, tlen);
            writeln!(out, "d {} {}|{}", n, hex(&t), answer_decode(e, &t)).unwrap();
            // A text of any bytes, to be refused in every way.
            let wlen = r.below(12);
            let w: Vec<u8> = (0..wlen).map(|_| r.next() as u8).collect();
            writeln!(out, "d {} {}|{}", n, hex(&w), answer_decode(e, &w)).unwrap();
        }
        // Long inputs, for the code that takes 16 or 24 bytes at a time: every length to 600, and a text of about
        // the same length, sometimes with a wrong character or padding inside.
        for len in 0..600usize {
            let x: Vec<u8> = (0..len).map(|_| r.next() as u8).collect();
            let s = e.encode(&x);
            writeln!(out, "e {} {}|0 0 {}", n, hex(&x), hex(s.as_bytes())).unwrap();
            writeln!(out, "d {} {}|{}", n, hex(s.as_bytes()), answer_decode(e, s.as_bytes())).unwrap();
            let t = text(&mut r, e, s.len());
            writeln!(out, "d {} {}|{}", n, hex(&t), answer_decode(e, &t)).unwrap();
        }
    }
}
