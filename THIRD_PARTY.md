# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `data-encoding`

Copyright (c) 2015-2020 Julien Cretin, and the authors of [ia0/data-encoding](https://github.com/ia0/data-encoding),
under the [MIT](licenses/data-encoding/LICENSE) license.

| Files | Follow |
|:--|:--|
| `data_encoding/src/lib.rt` | The interface of version 2.11.1: `Encoding` with its methods, `DecodeError`, `DecodeKind` and `Character` with their messages, the sixteen constants, the order in which texts are checked and the places of the errors |

`tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it. No copy of it is in this repository.

## Proofs and files from other ports

The shape of `tests/vector_test`, `bench`, `example` and the documents, the planted bugs, and the way the proofs treat
a slice, a loop over indices and the ASCII of a `String` are adapted from
[bech32-rattle](https://github.com/jiayaoqijia/bech32-rattle), which took them from
[base32-rattle](https://github.com/jiayaoqijia/base32-rattle), [hex-rattle](https://github.com/jiayaoqijia/hex-rattle)
and [base16ct-rattle](https://github.com/jiayaoqijia/base16ct-rattle). The digits in base 256 of a block follow
[base64-rattle](https://github.com/jiayaoqijia/base64-rattle) and
[bs58-rattle](https://github.com/jiayaoqijia/bs58-rattle). They are under the same license and have the same authors.

## The vector code of base64-rattle

[base64-rattle](https://github.com/jiayaoqijia/base64-rattle), at commit `8fe38d3`, by the same authors and under the
same license, gave the code that reads and writes base 64 in vectors of 32 bytes, with its proofs:

| Here | There | Changes |
|:--|:--|:--|
| `data_encoding/src/wide.rt` | `base64/src/wide.rt` | The names of the definition, and the two alphabets as constants |
| `data_encoding/specs/Rfc.antt` | `base64/specs/Lib.antt` | The module's name |
| `data_encoding/proofs/B64Groups.antt`, `B64Lanes.antt`, `B64Steps.antt`, `B64Wide.antt`, `B64Simd.antt`, `B64Tables.antt` | `base64/proofs/Groups.antt`, `Lanes.antt`, `Steps.antt`, `Wide.antt`, `Simd.antt`, `Tables.antt` | The names of the modules; `B64Tables.antt` without the tables of single symbols |

`data_encoding/src/hex.rt`, `proofs/HexSimd.antt`, `proofs/HexVectors.antt`, `proofs/B64Vectors.antt` and
`proofs/B64Reading.antt` are new, and follow the same way of proving one lane at a time.

## The definition

`data_encoding/specs/Lib.antt` follows [RFC 4648](https://www.rfc-editor.org/rfc/rfc4648) for the blocks and the
padding, and the crate for the bit order, the trailing bits and the places of errors. It copies no text from either.
The alphabets of the constants come from RFC 4648, [RFC 5155](https://www.rfc-editor.org/rfc/rfc5155) and DNSCurve.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
