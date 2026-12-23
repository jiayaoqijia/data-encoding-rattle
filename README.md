<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">data-encoding-rattle</h1>

<p align="center">
  <strong>Hexadecimal, base 32 and base 64, proved correct</strong>
  <br />
  The Rust crate <a href="https://github.com/ia0/data-encoding"><code>data-encoding</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/round%20trip-proved-brightgreen" alt="round trip: proved" />
  <img src="https://img.shields.io/badge/unsafe-1%20call%2C%20proved-brightgreen" alt="unsafe: 1 call, proved" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20data--encoding%202.11.1-351%2C168%20cases-blue" alt="tested against data-encoding 2.11.1: 351,168 cases" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/ia0/data-encoding"><img src="https://img.shields.io/badge/port%20of-data--encoding-dea584?logo=rust&amp;logoColor=white" alt="port of: data-encoding" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and
> nobody has audited this code for security. The interface may change without notice.

> [!IMPORTANT]
> **Only tested, not proved:** that the symbols of the sixteen constants are those of the RFCs, and that the port
> gives the same results as the Rust crate, in 351,168 cases. **Neither proved nor tested:** the messages of the
> errors, and that the time of a call doesn't depend on the data.
> **Limits:** base 32, and inputs of 16 bytes, are 1.3 to 2.3 times slower than the Rust crate; base 64 and
> hexadecimal are faster from 1000 bytes. **Missing:** the MIME encodings and all others that
> ignore characters or wrap lines, `Specification`, and `decode_mut`. The [whole list](#what-is-missing) is below.

`data-encoding` writes bytes as text with symbols of 1 to 6 bits: hexadecimal, the base 32 and base 64 of RFC 4648
with and without padding, base 32 for DNSSEC and DNSCurve, and encodings of your own. It also says where a text goes
wrong first: a length that no text has, a character that isn't a symbol, bits set past the last byte, or padding in
the wrong place. This port has the same constants and functions. It is proved that each gives exactly the text, the
bytes or the error that a short definition says, for every input, and that decoding what was encoded gives it back.

```rust
use data_encoding::{BASE64, HEXLOWER};

let text = BASE64.encode(b"Hello, world!");
assert!(text == "SGVsbG8sIHdvcmxkIQ==");
assert!(BASE64.decode(text.as_bytes())? == b"Hello, world!".to_vec());
assert!(HEXLOWER.encode(b"\x00\xff") == "00ff");

let error = BASE64.decode(b"SGVsbG9=").unwrap_err();
assert!(error.position == 6); // non-zero trailing bits
```

| Claim | Basis |
|:--|:--|
| `encode` gives exactly the text of the definition, and it is ASCII | **Proved**, for every input |
| `decode` gives exactly the bytes of the definition, or the first error with its place and kind | **Proved**, for every input |
| `new`, `translate`, `check_trailing_bits`, `interpret_byte`, `is_canonical`, `encode_len`, `decode_len` | **Proved** |
| Nothing panics, every call ends, and no memory is read or written that shouldn't be | **Proved** |
| Decoding what was encoded gives it back, for every width, bit order and padding | **Proved** |
| The sixteen constants have the symbols of their RFCs | **Tested** against the crate |
| It gives the same results as the Rust crate, in 351,168 cases | **Tested** |
| The messages of the errors, and the time of a call | Neither proved nor tested |
| Base 64 and hexadecimal 1.8 to 4.9 times faster than the Rust crate at 64 KiB, base 32 2.3 times slower | **Measured**, on one machine |

## Features

- **Symbols of 1 to 6 bits**, the most or the least significant bit first, with or without padding, and with the
  bits past the last byte checked or not.
- **Sixteen constants**: `HEXLOWER`, `HEXLOWER_PERMISSIVE`, `HEXUPPER`, `HEXUPPER_PERMISSIVE`, `BASE32`,
  `BASE32_NOPAD`, `BASE32_NOPAD_NOCASE`, `BASE32_NOPAD_VISUAL`, `BASE32HEX`, `BASE32HEX_NOPAD`, `BASE32_DNSSEC`,
  `BASE32_DNSCURVE`, `BASE64`, `BASE64_NOPAD`, `BASE64URL` and `BASE64URL_NOPAD`.
- **Encodings of your own**, with `Encoding::new`, `translate` and `check_trailing_bits`, all `const fn`.
- **Exact errors**: `Length`, `Symbol`, `Trailing` or `Padding`, at the place the crate gives.
- **The round trip is proved**, so a proof of yours that encodes and decodes needs no reasoning about bits.

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3, [Rust](https://rustup.rs) and
[Bazelisk](https://bazel.build/install/bazelisk), installed as `bazel`. Rattle has no package manager and no binary
release, so build its compiler from source first. That takes four to six hours, needs 32 GiB of memory, and has to be
done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

All of it, from Rattle to the benchmarks. Clone Rattle, build it, get this repository beside it, check every proof,
and run the tests:

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)

# This repository, beside it
git clone https://github.com/jiayaoqijia/data-encoding-rattle.git
cd data-encoding-rattle
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
(cd tests/oracle && cargo run --release -- ../vectors/cases.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/cases.txt

# Compare the speed with the Rust crate
bazel run //bench
(cd bench/rust && cargo run --release)
(cd bench/rust && RUSTFLAGS="-C target-feature=+avx2" cargo run --release)
```

The first build also checks the proofs of Rattle's standard library, which took about 25 minutes here. This library's
own proofs take a few minutes more.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "data_encoding_rattle")
local_path_override(module_name = "data_encoding_rattle", path = "../data-encoding-rattle")
```

and depend on the library in your `BUILD.bazel`. The constants need `const_eval`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@data_encoding_rattle//data_encoding",
    ],
    const_eval = True,
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. This is the core of the
definition that the contracts rest on, from [`data_encoding/specs/Lib.antt`](data_encoding/specs/Lib.antt). Texts are
lists of bytes, and `b` is the width of a symbol:

```
a block = enc b bytes = dec b symbols (1 byte and 8, 4 or 2 symbols for b = 1, 2, 4; 3 and 8 or 4 for b = 3, 6;
          5 and 8 for b = 5), as one number in which each byte, and each symbol, is a digit

encode = for each block of the bytes, the character of each of its symbols, as many as the bytes need,
         then padding up to a whole block if the encoding has it

decode = the length first (Length); then, block by block if there is padding: the first character that isn't a symbol
         (Symbol), the padding at the end of a block, which has to leave a number of symbols that a block can end
         with (Padding), and the bits of the last symbol past the last byte (Trailing); then the bytes of the blocks
```

The full text, in AnTT, is 140 lines, with 24 more for RFC 4648's text of base 64 in
[`data_encoding/specs/Rfc.antt`](data_encoding/specs/Rfc.antt), which the vector code is proved against. The round
trip and its steps, in [`data_encoding/specs/RoundTrip.antt`](data_encoding/specs/RoundTrip.antt), add 670.

```mermaid
flowchart LR
    src["<b>data_encoding/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>data_encoding/specs</b><br/>what a text stands for"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>data_encoding/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

| Function | Promise |
|:--|:--|
| `Encoding::new` | The symbols, the table `table` that reads each back, with the padding as `with_pad`, and the width, order and padding asked for |
| `translate` | The table `translated`: each character of `from` is read as the one at its place in `to` |
| `check_trailing_bits` | The check as asked, and always for widths that fill whole bytes, as in the crate |
| `bit_width`, `interpret_byte` | The width; the symbol and its value, the padding, or an invalid character, as the table says |
| `is_canonical` | `canonical`: the bits past the last byte are checked, and each character read is the one its value is written as |
| `encode_len` | `encode_len` of the length |
| `encode`, `encode_append` | `encode` of the bytes, appended for `encode_append` |
| `decode_len` | `decode_len` of the length: the most bytes it gives, or where it goes wrong |
| `decode` | `decode` of the text |

Nothing panics, and every call ends. The text that `encode` writes is proved to be ASCII, which is what lets it be a
`String` without a check. [`data_encoding/specs/RoundTrip.antt`](data_encoding/specs/RoundTrip.antt) has the laws for
callers:

| Lemma | Says |
|:--|:--|
| `decode-encode` | For an encoding whose table reads each symbol back as its value, and its padding as padding, `decode` of what `encode` writes is `Ok` of the same bytes, for every width, bit order, trailing check and list of bytes |
| `new-reads-back` | The table that `Encoding::new` makes does that, when the symbols are distinct and the padding isn't one of them, as the crate's `Specification` asks |
| `block-back` | The symbols of a block make its number again, and each byte comes back from that number |
| `bits-zero` | The bits of a written text past the last byte are 0, so the trailing check passes |

[`example`](example) has a function that writes a text again in another encoding, with a contract that the default
tactic proves alone.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definition and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. They are the part to review: the ones in [`data_encoding/src`](data_encoding/src), and the definition above.
  The round trip is a check on the definition, and the 351,168 cases check it against the crate.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's [threat
  model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The time that a call takes depends on the data. A program can still end because it has no stack or heap left.
[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones:

| Code | Contracts | Definition, and laws for callers with their proofs | Proofs of the code |
|--:|--:|--:|--:|
| 785 | 186 | 833 | 3,414 |

The writing half was quick: each loop follows a block or a symbol, and the definition builds the text in the same
steps. Reading took most of the proofs. The definition reads a padded text block by block, as the crate does, so that
the first error is the crate's, and each kind of error needed a lemma that it stays the first once found. The round
trip came last and went fast: a block is one number with two sets of digits, in base 256 and in base `2 ^ b`, so two
lemmas about digits did most of it, and the counts of symbols and blocks were proved once for each of the six
widths.

The loops of one width came later, for speed, and added 173 lines of code and 602 of proofs: seven loops for whole
blocks, of hexadecimal, base 32 and base 64, written with constants, and for each one lemma that the definition at
that width is those constants, `chars6-step`, `pad6-step` and the like, in
[`data_encoding/proofs/Wide.antt`](data_encoding/proofs/Wide.antt).

The vector code came last, and added 252 lines of code, 62 of contracts, 30 of definition and 1,991 of proofs. Of
those proofs, 990 lines came with base 64's vector code from base64-rattle, and needed only new names. The new part
was the bridge: the vector code is proved against RFC 4648's text of 24 bytes, and this library's definition speaks of
blocks, so a lemma by induction on the 8 blocks, in
[`data_encoding/proofs/B64Vectors.antt`](data_encoding/proofs/B64Vectors.antt) and
[`B64Reading.antt`](data_encoding/proofs/B64Reading.antt), reads RFC 4648's text a group at a time and shows each
group to be one block of `chars`, `pad_blocks` or `bytes`. The hexadecimal kernel took less: its contract says what
each pair of lanes holds, the constants of its shuffles are checked by computing them, and decoding is proved by
writing the bytes again and comparing, so the reading of a digit as a number needs no proof at all.

## Design

**Writing.** `write` reads each block of bytes as one number of at most 40 bits, and takes its symbols with `>>` and
`%`, from the high or the low end. A short last block gives only the symbols its bytes need, and padding follows if
the encoding has it. For hexadecimal, base 32 and base 64 with the most significant bits first, `write4`, `write5`
and `write6` write the whole blocks first, with the width a constant, and `write` goes on from there.

**Reading.** `decode` checks the length first. Without padding, it reads the text as one part: the first character
that isn't a symbol, the bits of the last symbol past the last byte, and then the bytes of each block. With padding, it
does that for each block, after it takes off the padding at the block's end. For the same three widths, `part4`,
`part5` and `part6` read the whole blocks of a part, and `read5` and `read6` read padded base 32 and base 64 block by
block for as long as every character is a symbol, before the general loop takes over at the first block that isn't.

```mermaid
flowchart LR
    t["a text"] --> len["<b>the length</b>"]
    len -- "Length" --> err["an error"]
    len --> blk["<b>each block</b><br/>padding off"]
    blk -- "Padding" --> err
    blk --> sym["<b>symbols</b><br/>and trailing bits"]
    sym -- "Symbol, Trailing" --> err
    sym --> ok["the bytes"]
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef done fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class len,blk,sym step
    class ok done
    class err bad
```

**Vectors.** For `BASE64`, `BASE64_NOPAD`, `BASE64URL` and `BASE64URL_NOPAD`, and any encoding with the same
symbols, the width 6 and the most significant bits first, `write6` first writes 24 bytes at a time, as 32 symbols in
one vector, and `read6` reads padded base 64 32 characters at a time. That code is
[base64-rattle](https://github.com/jiayaoqijia/base64-rattle)'s, with its proofs: the bytes cut into groups of 6 bits
by a shuffle and shifts, each value turned into its symbol by a lookup of 16 lanes, and back. It is proved against RFC
4648's text of the 24 bytes, and one lemma says that this is 8 more blocks of the definition here. `write4` and
`part4` do the same for `HEXLOWER` and `HEXUPPER` and their permissive forms, 16 bytes at a time: each byte twice in a
vector, shifted by 4 or 0, the low 4 bits looked up among the 16 digits; back, the digits read as nibbles, joined, and
written again to check that they were the digits. The vector code runs only when the symbols, or the table of values,
are those of an alphabet that it knows, which each call checks first. A vector that holds a character that isn't a
symbol is left to the plain loop, so the error and its place are the same as before. The search for the first
character that isn't a symbol, which decoding without padding does before it reads the bytes, also takes 32
characters at a time with the same code while they are all symbols, and goes on one at a time from the first vector
that has another. The vector code is plain Rattle with `Simd`, and no assembly.

An `Encoding` here is a plain value with six fields, where the crate's is a byte string that it slices. `new` takes
the symbols, the width, the order and the padding, where the crate builds an encoding from a `Specification`. `new`
takes a character that stands twice, the later value winning, where the crate refuses it.

## API

| Part | Available |
|:--|:--|
| `Encoding` | `new`, `translate`, `check_trailing_bits`, `bit_width`, `interpret_byte`, `is_canonical`, `encode_len`, `encode`, `encode_append`, `decode_len`, `decode`, with `Clone` and `Copy` |
| Constants | The sixteen above |
| `DecodeError` | `position` and `kind`, with `Display` as in the crate |
| `DecodeKind` | `Length`, `Symbol`, `Trailing`, `Padding`, with `Display` |
| `Character` | `Symbol { value }`, `Padding`, `Ignored`, `Invalid` |

### What is missing

- `BASE64_MIME` and `BASE64_MIME_PERMISSIVE`, and every encoding that ignores characters or wraps lines.
- `Specification`, with its errors, and `specification()`.
- `decode_mut` with `DecodePartial`, `encode_mut`, the `Encoder` and `Display` adapters, and the writers to
  `fmt::Write` and `io::Write`.

## Use it with an AI model

[`skills/data-encoding-rattle`](skills/data-encoding-rattle/SKILL.md) is a skill for Claude Code and other tools that
read [Agent Skills](https://agentskills.io). It tells the model how to add the library to a project, what each
function promises, and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/data-encoding-rattle
/plugin install data-encoding-rattle@data-encoding-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/data-encoding-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Read a key in base 64 from a file, refuse it unless it is 32 bytes, print it in hexadecimal, and prove that a text
> with a character outside the alphabet is refused at that character.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`data_encoding/src`](data_encoding/src) | The code, with its contracts |
| [`data_encoding/specs`](data_encoding/specs) | The definition of the text, and the laws for callers with their proofs |
| [`data_encoding/proofs`](data_encoding/proofs) | The proofs of the code |
| [`example`](example) | A small program with a contract and its proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crate |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program replays 351,168 cases, and compares each with what the Rust crate 2.11.1 gave. They cover 24
encodings: the sixteen constants, and eight made with `Specification`, for widths 1 to 6, both bit orders, padding
with `=` and `#`, and trailing bits checked or not. For each encoding: `bit_width` and `is_canonical`, `interpret_byte`
of all 256 bytes, `encode_len` and `decode_len` for lengths 0 to 199, and 3,000 rounds of `encode` of random bytes,
`encode_append` every eighth time, `decode` of what was written, of a text of symbols with padding or a wrong
character put in, and of random bytes. Then, for the code that takes 16 or 24 bytes at a time, every length from 0 to
599: `encode`, `decode` of what was written, and `decode` of a text as long with padding or a wrong character put in.
Every kind of error comes up. The [quickstart](#quickstart) has the commands.

<details>
<summary><b>Forty-six planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time:

- `Encoding::new` gives the padding the value 129
- `Encoding::new` stops one symbol early
- `check_trailing_bits` drops the case of widths that fill whole bytes
- `interpret_byte` reads 129 as padding
- `encode_len` rounds down
- `encode_append` writes the text twice
- `write` pads with `=` whatever the padding
- `decode_len` gives the wrong place for a padded length
- `decode_len` takes one character as a whole
- the trailing check reads the high bits for the most significant bit first
- `decode` takes a block of padding only
- `decode` reads half of the blocks

Each time the build stopped with a goal that was open or false for some value, and made no executable. Bugs that the
build refused only because a proof no longer fit the code aren't counted, and neither is one that it took: checking
the trailing bits only when a part has more than one character, which no part of one character can tell apart, since
one symbol of 1 to 6 bits never makes a byte.

Thirteen more went into the loops of one width, and were refused in the same way:

| Bug | What refused it |
|:--|:--|
| `write6` counts blocks of two bytes | The count of its whole blocks, at a text of 2 bytes |
| `write6`, `write5` and `write4` skip every other block | The bound of the loop, at one block |
| `read6` counts the block it stopped at | The goal of `read6` |
| `read5` says no block was read | The goal of `read5` |
| `part6` and `part5` skip every other block | The bound of the loop, at one block |
| `part4` swaps the two digits, `part5` the first two | The number of the block, at a value of 16 and of `2 ^ 35` |
| `write`, `part` and `decode` call `write4`, `part6` and `read5` for either bit order | Their `requires` |

A harmless change was accepted: `b + a * 16` for `a * 16 + b` in `part4`. Seven other bugs, and three harmless
changes (`a > 63` for `a >= 64` in `read6`, the byte taken modulo 256 in `write4`, and the bytes of `write5` added in
another order), were refused only because a proof no longer fit the code: the answers of these loops name each step
and each term, so a change in a shift or a name stops them before a goal is checked.

Twenty-one more went into the vector code and the loops that call it, and were refused:

| Bug | What refused it |
|:--|:--|
| A wrong constant in a shuffle of `wide::split`, `wide::join` or `hex::digits` | The shuffle is not the one proved; for `join`, the lane that moved |
| A wrong step in the lookup of `wide::symbols`, `/` read as 62 by `wide::values`, a wrong mask in `hex::digits` | The check of the table, or the lane of that value |
| `base64_alphabet` checks 63 symbols, `hex_alphabet` skips the digit 0 | Their goals, open |
| `write_vectors` counts 9 blocks for 8, `read_vectors` keeps 23 bytes of 24, `part_hex` counts 15 for 16 | The count, at that number |
| `write_hex` reads a byte late, `part_hex` and `part_vectors` read from the start of the text and not from `s` | The place of the vector |
| `read6` skips a block after the vectors | The goal of `read6`, at one vector and one block |
| The search for the first bad character counts 33 digits for a vector of 32, or skips a vector without looking at it | The bound, at 32 characters; a fact that its proof names, gone |
| `encode` starts its text with `=` | The goal of `encode`, open |

Four of these (`write_vectors` writing nothing, `base64_values` skipping its last symbol, `hex::decode` taking any
text, and the skipped vector) were refused only because a fact that a proof names was gone.
A twenty-second change was accepted: `hex::decode` joining the two digits in the wrong order. It is no fault, since
`hex::decode` writes its bytes again and compares them with the text, so such a join only sends every vector back to
the plain loop.

</details>

## Benchmarks

One call, and the lower the better. `Rust` is `data-encoding` 2.11.1, compiled by rustc 1.97 with LTO. Rattle always
assumes a processor with AVX2, and the last column lets rustc assume it too. Each figure is the best of five runs,
each the best of nine, taken in turns on one core of a shared machine.

| Call | Length | This crate | Rust | Rust with AVX2 |
|:--|:--|--:|--:|--:|
| `HEXLOWER.encode` | 16 bytes | 48 ns | 55 ns | 60 ns |
| `HEXLOWER.decode` | 16 bytes | 94 ns | 70 ns | 73 ns |
| `HEXLOWER.encode` | 1000 bytes | 266 ns | 1.02 µs | 1.01 µs |
| `HEXLOWER.decode` | 1000 bytes | 967 ns | 1.57 µs | 1.58 µs |
| `HEXLOWER.encode` | 64 KiB | 12.8 µs | 63.0 µs | 64.3 µs |
| `HEXLOWER.decode` | 64 KiB | 54.7 µs | 99.8 µs | 99.8 µs |
| `BASE32.encode` | 16 bytes | 98 ns | 75 ns | 78 ns |
| `BASE32.decode` | 16 bytes | 124 ns | 91 ns | 95 ns |
| `BASE32.encode` | 1000 bytes | 2.08 µs | 963 ns | 926 ns |
| `BASE32.decode` | 1000 bytes | 2.14 µs | 1.36 µs | 1.44 µs |
| `BASE32.encode` | 64 KiB | 133 µs | 59.3 µs | 57.9 µs |
| `BASE32.decode` | 64 KiB | 134 µs | 83.7 µs | 86.8 µs |
| `BASE64.encode` | 16 bytes | 88 ns | 69 ns | 73 ns |
| `BASE64.decode` | 16 bytes | 123 ns | 81 ns | 77 ns |
| `BASE64.encode` | 1000 bytes | 338 ns | 737 ns | 697 ns |
| `BASE64.decode` | 1000 bytes | 461 ns | 1.43 µs | 1.23 µs |
| `BASE64.encode` | 64 KiB | 14.1 µs | 46.6 µs | 43.8 µs |
| `BASE64.decode` | 64 KiB | 19.9 µs | 91.7 µs | 81.3 µs |

Where this port is slower: base 32 everywhere, at 1.3 to 2.3 times, and inputs of 16 bytes, at 1.3 to 1.6 times for
decoding and for base 64. Where it is faster: from 1000 bytes up, base 64 at 2.1 to 4.6 times, encoding hexadecimal at
3.8 to 4.9 and decoding it at 1.6 to 1.8, since the Rust crate takes a byte or a block at a time, and this port 16 or
24 bytes with the vector code. Decoding without padding still reads the text twice, once for the first character that
isn't a symbol and once for the bytes, both in vectors. Base 32 has no vector code yet; its whole blocks go through a
loop where the width is a constant. A call of 16 bytes pays for the dispatch of a general encoding and for the checks
of its length.

## FAQ

**Why is `BASE64.is_canonical()` false?** The crate says that an encoding with padding isn't canonical, and here the
padding character is one that the table reads but that isn't a symbol, so `canonical` is false for it too.

**Why does `BASE32_NOPAD_VISUAL` read `0` as `O`?** That is what `translate` does: the crate's constant reads `0`, `1`,
`l` and `8` as `O`, `I`, `I` and `B`.

**Is it constant time?** No. The code branches on each character and reads a table indexed by it. Don't use it for
secrets where the time can be measured.

**Which of the crate's advisories does this rule out?** RustSec lists none for `data-encoding`.

## Security

Please report security bugs
[privately on GitHub](https://github.com/jiayaoqijia/data-encoding-rattle/security/advisories/new) and not in a public
issue. [SECURITY.md](SECURITY.md) says more.

## Contributing

[CONTRIBUTING.md](CONTRIBUTING.md) says how to build, test and propose a change.

## License and credits

GPL-3.0-only, see [LICENSE](LICENSE). The interface and the algorithm are those of the Rust crate
[`data-encoding`](https://github.com/ia0/data-encoding) by Julien Cretin, under MIT, whose notice is in
[`licenses/data-encoding`](licenses/data-encoding). [THIRD_PARTY.md](THIRD_PARTY.md) has the details.
