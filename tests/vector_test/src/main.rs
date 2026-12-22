// Copyright 2026 The data-encoding-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Reads the file named on the command line, which tests/oracle wrote, and compares each answer. The first lines of
// tests/oracle say how to read it.

use data_encoding::{Character, DecodeKind, Encoding};

const C16: Encoding = Encoding::new(b"01", 1, true, None);
const C17: Encoding = Encoding::new(b"0123", 2, false, None);
const C18: Encoding = Encoding::new(b"01234567", 3, true, Some(b'='));
const C19: Encoding = Encoding::new(b"01234567", 3, false, None).check_trailing_bits(false);
const C20: Encoding = Encoding::new(b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567", 5, false, Some(b'='));
const C21: Encoding = Encoding::new(b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/", 6, false, None)
    .check_trailing_bits(false);
const C22: Encoding = Encoding::new(b"abcdefghijklmnopqrstuvwxyz012345", 5, true, Some(b'#')).check_trailing_bits(false);
const C23: Encoding = Encoding::new(b"0123456789abcdef", 4, false, None);

fn encoding(n: usize) -> Encoding {
    match n {
        0 => data_encoding::HEXLOWER,
        1 => data_encoding::HEXLOWER_PERMISSIVE,
        2 => data_encoding::HEXUPPER,
        3 => data_encoding::HEXUPPER_PERMISSIVE,
        4 => data_encoding::BASE32,
        5 => data_encoding::BASE32_NOPAD,
        6 => data_encoding::BASE32_NOPAD_NOCASE,
        7 => data_encoding::BASE32_NOPAD_VISUAL,
        8 => data_encoding::BASE32HEX,
        9 => data_encoding::BASE32HEX_NOPAD,
        10 => data_encoding::BASE32_DNSSEC,
        11 => data_encoding::BASE32_DNSCURVE,
        12 => data_encoding::BASE64,
        13 => data_encoding::BASE64_NOPAD,
        14 => data_encoding::BASE64URL,
        15 => data_encoding::BASE64URL_NOPAD,
        16 => C16,
        17 => C17,
        18 => C18,
        19 => C19,
        20 => C20,
        21 => C21,
        22 => C22,
        _ => C23,
    }
}

// The number at `from`, and where the next field starts.
fn number(data: &[u8], from: usize) -> (usize, usize) {
    let mut i = from;
    let mut value: usize = 0;
    while i < data.len() && data[i] != b' ' && data[i] != b'|' && data[i] != b'\n' && value < 1000000 {
        value = value * 10 + (data[i] - b'0') as usize;
        i += 1;
    }
    (value, i + 1)
}

fn digit(c: u8) -> u8 {
    if c <= b'9' { c - b'0' } else { c - b'a' + 10 }
}

// The bytes written in hexadecimal at `from`, and where the next field starts.
fn bytes(data: &[u8], from: usize) -> (Vec<u8>, usize) {
    let mut out = Vec::new();
    let mut i = from;
    if i < data.len() && data[i] == b'-' {
        return (out, i + 2);
    }
    while i + 1 < data.len() && data[i] != b' ' && data[i] != b'|' && data[i] != b'\n' {
        out.push(digit(data[i]) * 16 + digit(data[i + 1]));
        i += 2;
    }
    (out, i + 1)
}

fn hex(bytes: &[u8]) -> Vec<u8> {
    let digits = b"0123456789abcdef";
    let mut out = Vec::new();
    if bytes.is_empty() {
        out.push(b'-');
    }
    for &b in bytes {
        out.push(digits[(b / 16) as usize]);
        out.push(digits[(b % 16) as usize]);
    }
    out
}

fn kind(k: DecodeKind) -> usize {
    match k {
        DecodeKind::Length => 1,
        DecodeKind::Symbol => 2,
        DecodeKind::Trailing => 3,
        DecodeKind::Padding => 4,
    }
}

fn text(a: usize, b: usize, out: &[u8]) -> Vec<u8> {
    let mut line = format!("{} {} ", a, b).into_bytes();
    line.extend_from_slice(&hex(out));
    line
}

fn answer(k: u8, e: &Encoding, input: &[u8]) -> Vec<u8> {
    if input.len() >= 1 << 40 {
        return Vec::new();
    }
    if k == b'i' {
        return format!("{} {}", e.bit_width(), if e.is_canonical() { 1 } else { 0 }).into_bytes();
    }
    if k == b'c' {
        if input.is_empty() {
            return Vec::new();
        }
        return match e.interpret_byte(input[0]) {
            Character::Symbol { value } => format!("0 {}", value).into_bytes(),
            Character::Padding => b"1 0".to_vec(),
            Character::Ignored => b"2 0".to_vec(),
            Character::Invalid => b"3 0".to_vec(),
        };
    }
    if k == b'l' {
        let d = match e.decode_len(input.len()) {
            Ok(d) => format!("0 {}", d),
            Err(x) => format!("{} {}", kind(x.kind), x.position),
        };
        return format!("{} {}", e.encode_len(input.len()), d).into_bytes();
    }
    if k == b'e' {
        return text(0, 0, e.encode(input).as_bytes());
    }
    if k == b'a' {
        let mut s = String::from("ab");
        e.encode_append(input, &mut s);
        return text(0, 0, s.as_bytes());
    }
    match e.decode(input) {
        Ok(v) => text(0, 0, &v),
        Err(x) => text(kind(x.kind), x.position, &[]),
    }
}

fn main() {
    let mut passed = 0;
    let mut failed = 0;
    let path = match std::env::args().nth(1) {
        Some(path) => path,
        None => {
            println!("name the file that tests/oracle wrote");
            std::process::exit(2);
        }
    };
    let data = match std::fs::read(&path) {
        Ok(data) => data,
        Err(_) => {
            println!("cannot read {}", path);
            std::process::exit(2);
        }
    };
    let mut from = 0;
    while from < data.len() {
        let k = data[from];
        let (n, next) = number(&data, from + 2);
        let (input, begin) = bytes(&data, next);
        let mut end = begin;
        while end < data.len() && data[end] != b'\n' {
            end += 1;
        }
        let got = answer(k, &encoding(n), &input);
        if got.as_slice() == &data[begin..end] {
            passed += 1;
        } else {
            failed += 1;
            if failed < 20 {
                println!("wrong: the case at byte {}", from);
            }
        }
        from = end + 1;
    }
    println!("vector_test: {} passed, {} failed", passed, failed);
    if failed != 0 || passed < 2 {
        std::process::exit(1);
    }
}
