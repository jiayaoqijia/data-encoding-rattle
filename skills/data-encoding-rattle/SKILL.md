---
name: data-encoding-rattle
description: "Use data-encoding-rattle, proved hexadecimal, base 32 and base 64 for Rattle, with the interface of the Rust crate `data-encoding`: HEXLOWER, BASE32, BASE64, BASE64URL and the other constants, encodings of 1 to 6 bits with either bit order and padding, and errors with their place and kind. Use when Rattle code (.rt files) writes or reads such text, when porting Rust code that uses the `data-encoding` crate, or when a proof has to say what such a text stands for or which texts are refused."
license: GPL-3.0-only
---

# data-encoding-rattle

Text of symbols of 1 to 6 bits, as the Rust crate `data-encoding` 2.11.1 writes and reads it: hexadecimal, the base 32
and base 64 of RFC 4648, and encodings of your own. Its contracts are proved, and so is the round trip, so your own
proofs can build on them.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `data-encoding-rattle`. If there is none, clone
   `https://github.com/jiayaoqijia/data-encoding-rattle.git` beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "data_encoding_rattle")
   local_path_override(module_name = "data_encoding_rattle", path = "../data-encoding-rattle")
   ```

3. Add `"@data_encoding_rattle//data_encoding"` to the `deps` of the target in `BUILD.bazel`, beside
   `"@rattle//library/std"`, and set `const_eval = True`, which the constants need.

[`example`](../../example) is a whole program with a contract and its proof. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use data_encoding::{Encoding, BASE64, HEXLOWER};

let text = BASE64.encode(b"hi");                  // a String, "aGk="
let bytes = BASE64.decode(text.as_bytes());      // Ok(vec), or Err(DecodeError { position, kind })
let mine = Encoding::new(b"01234567", 3, true, Some(b'=')).check_trailing_bits(false);
```

- **`encode`, `encode_append`, `decode`, `encode_len` and `decode_len` require a length below `2 ^ 55`.** Check
  `input.len() < 1 << 40` first, as the example does, when the length comes from outside.
- **`Encoding::new(symbols, bit, msb, pad)`** requires `2 ^ bit` ASCII symbols, `bit` from 1 to 6, and ASCII padding.
  It takes the place of the crate's `Specification`. A character that stands twice is read as its later value.
- **`DecodeKind`** is `Length`, `Symbol`, `Trailing` or `Padding`, and `position` is the crate's.
- There are no ignored characters and no line wrapping: `BASE64_MIME` is missing.

## Prove with it

`Rattle.data_encoding.specs` has the definitions, on lists of bytes. A contract sees the fields of an `Encoding`:
`symbols`, `values`, `bit`, `msb`, `ctb` and `pad`.

| Word | Meaning |
|:--|:--|
| `encode syms b msb pad l` | The text of the bytes `l` |
| `encode_len b pad n` | Its length |
| `decode b msb ctb pad vals t` | `Ok` of the bytes of the text `t`, or `Err (position, kind)` |
| `decode_len b padded n` | `Ok` of the most bytes a text of `n` characters gives, or `Err (position, kind)` |
| `first_bad b vals t s n` | The first of `n` characters from `s` that isn't a symbol |
| `canonical b ctb syms vals` | What `is_canonical` gives |

`e.decode(t)` gives `elim result [ Ok v ↦ decode e.now.bit e.now.msb e.now.ctb e.now.pad e.now.values t.now ≡ Ok v
| Err x ↦ decode … ≡ Err (x.position, x.kind) ]`, and `e.encode(l)` gives `result ≡ encode e.now.symbols e.now.bit
e.now.msb e.now.pad l.now`. Import them under other names in a `ghost` line, as the example does, since the methods
have the same names.

`Rattle.data_encoding.specs.RoundTrip` has the laws for callers:

- `decode-encode syms vals b msb ctb pad l lo hi hb hv ok`: with `1 ≤ b ≤ 6`, every byte of `l` below 256, every
  symbol read back as its value (`value vals (get_or syms v 0) ≡ v` for `v < 2 ^ b`) and `pad_ok vals pad` (the
  padding read as 130), `decode b msb ctb pad vals (encode syms b msb pad l) ≡ Ok l`.
- `new-reads-back syms b pad`: the last two hypotheses hold for the table of `Encoding::new`, given distinct ASCII
  symbols and a padding that isn't one of them.

## Don't

- Don't trust the constants' alphabets on the proofs' word: the tests check them, the proofs don't.
- Don't take the time of a call as independent of the data. It isn't proved, and the code branches on the characters.
