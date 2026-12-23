# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

> [!IMPORTANT]
> **Only tested, not proved:** that the sixteen constants have the symbols of their RFCs, and that the port gives the
> same results as the Rust crate (351,168 cases). The contracts speak of the definition, not of the crate.
> **Neither proved nor tested:** the messages of the errors (`Display`), and anything about time.

## What is proved

**Encoding gives exactly the text**, for every encoding and every slice of bytes: for each block of bytes, the
characters of the symbols that its bytes need, the most or the least significant bits first, then the padding up to a
whole block if the encoding has it. The contracts are in [`data_encoding/src/lib.rt`](data_encoding/src/lib.rt), and
the text is defined in [`data_encoding/specs/Lib.antt`](data_encoding/specs/Lib.antt). The text is proved to be ASCII.
`encode_len` gives its length.

**Decoding gives exactly the bytes, or exactly the first error**, for every text. The definition says which texts are
refused and where: a length that no text has (`Length`, at the end of the last whole block, or where the symbols stop
making whole bytes); without padding, the first character that isn't a symbol (`Symbol`) and then bits set in the last
symbol past the last byte, when they are checked (`Trailing`); with padding, the same block by block, after the
padding at the end of a block is taken off, which has to leave at least one symbol and a number that a block can end
with (`Padding`). Every other text is read.

**Making an encoding.** `new` enters each symbol in the table with its value, and the padding as 130; `translate` reads
each character of `from` as the one at its place in `to`; `check_trailing_bits` sets the check, which stays on for
widths that fill whole bytes; `interpret_byte` and `is_canonical` say what the table says.

**Decoding undoes encoding**, in [`data_encoding/specs/RoundTrip.antt`](data_encoding/specs/RoundTrip.antt):

- `decode-encode`: for an encoding whose table reads each symbol back as its value and the padding character as
  padding, `decode` of what `encode` writes is `Ok` of the same bytes. It holds for every width from 1 to 6, both bit
  orders, with and without padding, with the trailing check on or off, and for every list of bytes.
- `new-reads-back`: the table that `Encoding::new` makes is such a table, when the symbols are distinct and the padding
  isn't one of them, which is what the crate's `Specification` checks.

The steps are laws of their own: `horner-digit` and `horner-digits` (a number and its digits in any base),
`block-back` (the symbols of a block make its number, and its bytes come back), `bits-zero` (the bits past the last
byte of a written text are 0), and `pad-block-ok` (each block of a padded text, the last with its padding, reads
back).

**They never panic, and always end.** Every index, every subtraction and every product is proved to be in range.

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- One function has an `unsafe` block, which turns the bytes of `write` into a `String`. The build asks for a proof that
  they are valid UTF-8, and has it: `new` takes only ASCII symbols and padding, and every byte written is one of them.
  No crate calls foreign code, sets `proved = False`, lists modules as `unproved` or adds an axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Are the constants those of RFC 4648, RFC 5155 and DNSCurve? | The tests compare each with the crate's. A wrong symbol in one would break no proof |
| Does it behave as the Rust crate does? | 351,168 cases give the same results. The contracts say nothing of the crate |
| Is an error's message right? | Nothing. The messages follow the crate's, but have no contract and aren't compared |
| Does the time depend on the data? | Yes: the code branches on each character and reads a table. Don't use it where that matters |
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

## What the proofs rest on

- **The definition of the text.** It is 140 lines, and the round trip is proved about it. The vector code of base 64
  is proved against RFC 4648's text, 24 lines more, and a lemma ties that to the definition.
- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions**: what that form means, the logic, and the contracts of the standard library.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.
- The last check used Bazel's disk cache from earlier builds.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
