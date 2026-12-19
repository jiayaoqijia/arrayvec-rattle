# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `arrayvec`

Copyright (c) Ulrik Sverdrup "bluss" 2015-2023, under the [MIT](licenses/arrayvec/LICENSE-MIT) or
[Apache-2.0](licenses/arrayvec/LICENSE-APACHE) license, as you choose.

| Files | Follow |
|:--|:--|
| `arrayvec/src` | The interface of version 0.7.9, in its `src`: the names, the signatures and what each method does |

The code inside is new. The crate uses raw memory, and this one Rattle's `Slot`, where the proof follows whether a slot
is full.

`tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it. No copy of it is in this repository.

## Rattle's library

Copyright 2026 Anthropic PBC, under [Apache-2.0](licenses/rattle/LICENSE).

| Files | Come from |
|:--|:--|
| Parts of `Runs.antt`, `Invariants.antt`, `Staying.antt` and `Texts.antt` in `arrayvec/proofs` | The proofs of `VecDeque`, of a test program with slots, of `Vec::retain_mut` and of `String`, with other names. A comment marks each part |

`Runs.antt` is taken from [smallvec-rattle](https://github.com/jiayaoqijia/smallvec-rattle), by the same authors and
under the same license as this repository.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
