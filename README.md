<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">arrayvec-rattle</h1>

<p align="center">
  <strong>A vector and a string with a fixed capacity, proved correct</strong>
  <br />
  The Rust crate <a href="https://github.com/bluss/arrayvec"><code>arrayvec</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-one%20call%2C%20proved-brightgreen" alt="unsafe: one call, proved" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20arrayvec%200.7.9-437%2C363%20cases-blue" alt="tested against arrayvec 0.7.9: 437,363 cases" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/bluss/arrayvec"><img src="https://img.shields.io/badge/port%20of-arrayvec-dea584?logo=rust&amp;logoColor=white" alt="port of: arrayvec" /></a>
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

An `ArrayVec<T, CAP>` is a vector with room for `CAP` elements in the value itself, and an `ArrayString<CAP>` is text of up
to `CAP` bytes. Neither ever uses the heap. What doesn't fit comes back as an error, or it's a panic.

```rust
use arrayvec::{ArrayString, ArrayVec};

let mut last: ArrayVec<u32, 4> = ArrayVec::new();
last.extend([3, 1, 4]);
last.push(1);
assert!(last.try_push(5).unwrap_err().element() == 5);  // full, so it comes back
last.remove(0);
assert!(last.as_slice() == &[1, 4, 1]);

let mut line: ArrayString<8> = ArrayString::new();
line.push_str("naïve");                                 // 6 bytes
assert!(line.try_push_str("té").is_err());              // 3 more don't fit
```

| Claim | Basis |
|:--|:--|
| Each method does what its contract says, and nothing reads or writes memory that it shouldn't | **Proved**, for every input |
| It gives the same results as the Rust crate, in 437,363 cases | **Tested** |
| Most calls take about as long as in the Rust crate, and `into_iter` and `drain` three to five times as long | **Measured**, on one machine |

**Related work.** [smallvec-rattle](https://github.com/jiayaoqijia/smallvec-rattle), by the same authors, has a vector that
goes to the heap when it is full. Rattle's own library has `Vec` and `String`, and the contracts here use their words.

## Features

- **Proved for every `T` and `CAP`**: each method does to the list of elements what its contract says.
- **No panic that the contract doesn't name**, and a twin that gives an error instead, such as `try_push` for `push`.
- **A string that is always UTF-8**, also after `pop`, `remove` and `truncate`.
- **No slot without a value is read**, and no value is dropped twice. `truncate`, `clear`, `retain` and the destructors drop
  what goes.
- **The methods of the Rust crate**, without [a few of them](#what-is-missing).

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3 and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`. Rattle has no package manager and no binary release, so build its compiler from source first. That takes four
to six hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)

# This repository, beside it
git clone https://github.com/jiayaoqijia/arrayvec-rattle.git
cd arrayvec-rattle
```

Then check every proof, and run the tests:

```bash
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release > ../vectors/crate.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/crate.txt
```

The first build also checks the proofs of Rattle's standard library, which took about half an hour on 8 cores. This
library's own proofs take a minute more.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "arrayvec_rattle")
local_path_override(module_name = "arrayvec_rattle", path = "../arrayvec-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@arrayvec_rattle//arrayvec",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. A contract sees an `ArrayVec` as
the list of its elements, just as it sees a `Vec`, and an `ArrayString` as the list of its bytes. This one, from
[`arrayvec/src/lib.rt`](arrayvec/src/lib.rt), is typical:

```rust
pub fn try_push(&mut self, element: T) -> Result<(), CapacityError<T>>
    ensures {
        elim result [
            | Ok _ ↦ length self.old < CAP × (self.new ≡ self.old ++ [ element ])
            | Err refused ↦ (length self.old ≡ CAP) × (refused ≡ element) × (self.new ≡ self.old)
        ]
    }
```

```mermaid
flowchart LR
    src["<b>arrayvec/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>arrayvec/specs</b><br/>what the contracts mean"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>arrayvec/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

- **What each method gives and leaves.** For example, `insert` leaves
  `take index self.old ++ (element ∷ drop index self.old)`.
- **When it may panic.** `push` does so only if the vector is full, `remove` only for an index past the end, and
  `ArrayString::truncate` only if the cut is inside a character. The methods that give a `Result` or an `Option` never do,
  but for `try_insert` with an index past the end.
- **What is dropped.** `truncate`, `clear`, `retain` and the destructors drop each element that goes.
- **UTF-8.** The bytes of an `ArrayString` are always valid. `from_byte_string` refuses all others, and says where they go
  wrong.
- **Agreement with slices and text.** `==`, `<` and `hash` give what they give for a slice, or for a `str`.
- **Memory safety.** Nothing reads a slot without a value, writes outside its memory or drops a value twice.
- **Every call ends**, if the methods of `T` and the closures do. `Debug`, `Display`, `extend` and `collect` are left out
  of that.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The contracts.** A proof shows that the code does what they say, not that they say what you want. They are the
  part to review: the ones in [`arrayvec/src`](arrayvec/src), which use the words of Rattle's own `Vec` and `String`.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The proofs say nothing about how long a call takes. A program can still end because it has no stack left, and a large
`CAP` takes its room there. What `write!` leaves in an `ArrayString` is only tested.
[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

[RustSec](https://rustsec.org) lists no advisory for `arrayvec`. The notes on version 0.7.9 name
[undefined behaviour](https://github.com/bluss/arrayvec/pull/332) in the slice, `Clone` and `Debug` of `IntoIter`, which that
version fixes. Here the build refuses code that reads a slot without a value.

## What it took

Lines, without comments and blank ones:

| Code | Contracts and specification | Proofs |
|--:|--:|--:|
| 829 | 296 | 1,873 |

That is a little more than two lines of proof for each line of code. Most of them are about the slots: which of them have
an element after a move, and that the elements are still in order. A reader can skip them, since the build checks them.
The contracts have to be read.

## Design

An `ArrayVec` has `CAP` slots and a length. The first slots, as many as the length says, have an element. A `Slot` takes no
room besides its element, so nothing marks it as full when the program runs. Only the proof knows, and it refuses a read
of an empty one.

`drain(1..3)` moves two elements to the slots of a new iterator, and closes the gap:

```mermaid
flowchart LR
    v["<b>vector</b>, length 4<br/>a b c d ·"] -- "move out" --> hole["a · · d ·"]
    v -- "b c" --> it["<b>iterator</b>, 2 left<br/>b c · · ·"]
    hole -- "move the rest down" --> done["<b>vector</b>, length 2<br/>a d · · ·"]
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef done fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    class hole step
    class it,done done
```

An `ArrayString` is an `ArrayVec` of bytes, with the proof that they are UTF-8.

## API

| Part | Available |
|:--|:--|
| Create an `ArrayVec` | `new`, `From` an array, `TryFrom` a slice, `FromIterator`, `Default`, `Clone`, `take` |
| Size | `len`, `is_empty`, `capacity`, `is_full`, `remaining_capacity` |
| Add | `push`, `try_push`, `insert`, `try_insert`, `try_extend_from_slice`, `Extend`, `io::Write` for bytes |
| Remove | `pop`, `remove`, `pop_at`, `swap_remove`, `swap_pop`, `truncate`, `clear`, `retain`, `drain` |
| Convert | `as_slice`, `as_mut_slice`, `into_inner`, `into_iter` |
| Compare and show | `==`, `<`, `Ord`, `Hash`, `Debug`, and all methods of slices |
| `ArrayString` | `new`, `from`, `from_byte_string`, `zero_filled`, `push`, `try_push`, `push_str`, `try_push_str`, `pop`, `remove`, `truncate`, `clear`, `as_str`, `as_bytes`, the sizes, `FromStr`, `TryFrom`, `Clone`, `==`, `<`, `Hash`, `Debug`, `Display`, `fmt::Write`, and all methods of `str` |
| `CapacityError` | `new`, `element`, `simplify`, `Debug`, `Display` |

### What is missing

- `as_mut_str`, `new_const`, `IntoIter::as_mut_slice`, and `Copy` for `ArrayString`.
- The comparison with a slice or a `&str`. Compare `as_slice()` or `as_str()` instead.
- The functions on raw memory: `set_len`, `push_unchecked`, `into_inner_unchecked`, `spare_capacity_mut`, `as_ptr`.
- `Borrow`, `Error` for `CapacityError`, and the crate's optional features, such as `serde`.
- A `no_std` build.

Two things differ:

- `drain` takes the range out at once, and gives an iterator that doesn't borrow the vector. In the Rust crate the rest
  moves when the iterator is dropped. You see a difference only if you leak the iterator.
- The length is a `usize`, and not a `u32`. So there is no limit on `CAP`, and a small vector may take 8 bytes more.

## Use it with an AI model

[`skills/arrayvec-rattle`](skills/arrayvec-rattle/SKILL.md) is a skill for Claude Code and other tools that read
[Agent Skills](https://agentskills.io). It tells the model how to add the library to a project, what each method
promises, and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/arrayvec-rattle
/plugin install arrayvec-rattle@arrayvec-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/arrayvec-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Keep the last 16 readings in an ArrayVec, and prove that the oldest one goes first.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`arrayvec/src`](arrayvec/src) | The code, with its contracts |
| [`arrayvec/specs`](arrayvec/specs) | The words that the contracts use, and a lemma for callers of `retain` |
| [`arrayvec/proofs`](arrayvec/proofs) | The proofs |
| [`example`](example) | A small program with contracts and their proofs, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that records what the Rust crate does |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays it |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program replays 437,363 random steps on vectors with room for 0, 1, 4, 8 and 16 elements, and on strings with
room for 0, 3, 8 and 20 bytes. After each it compares the answer and the contents with those of the Rust crate 0.7.9. The
texts have characters of one to four bytes, and some arrays of bytes aren't UTF-8. It also counts the drops of `Rc`s, and
writes with `write!`. No call in these runs panics. The [quickstart](#quickstart) has the commands.

<details>
<summary><b>Twenty-three planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time:

- `push` writes into a vector that is full, or refuses the last place
- `try_push` writes into a vector that is full
- `pop` takes the element before the last
- `insert` moves one element too few
- `try_insert` doesn't check the index
- `remove` moves the wrong elements down
- `swap_remove` doesn't see that it has the last one
- `try_extend_from_slice` doesn't count the elements that are there
- `drain` keeps the old length, or moves the rest from the wrong place
- `truncate` leaks an element
- `into_inner` gives an array with an empty place
- `retain` leaks what it rejects, or counts the wrong ones
- the iterator leaks the elements that are left
- `next_back` gives an element twice
- `write` counts bytes that didn't fit
- a string takes half of a character
- `ArrayString::pop` leaves a byte of the character
- `ArrayString::truncate` cuts a character
- `ArrayString::remove` moves too few bytes
- bytes that aren't UTF-8 become a string

Some proofs name the steps of the code, so a build also refuses a change there that does no harm. Each bug was
therefore read against its contract too, and breaks it.

</details>

## Benchmarks

Nanoseconds for an `ArrayVec` of `u32` with room for 64, and for an `ArrayString` with room for 64 bytes. The lower the
better. `Rust` is `arrayvec` 0.7.9, compiled by rustc 1.97 with LTO. The last column of each half is the same for a
processor with AVX2, which a Rattle program always needs. "Fill" is `try_extend_from_slice`.

| | 4 elements | Rust | Rust, AVX2 | 64 | Rust | Rust, AVX2 |
|:--|--:|--:|--:|--:|--:|--:|
| `push` each | 12.4 | **6.4** | 7.1 | **17.4** | 61.9 | 75.0 |
| `try_extend_from_slice` | 7.9 | 4.1 | **3.7** | 9.9 | 7.2 | **7.1** |
| `clone` | 17.0 | 12.0 | **9.8** | 16.0 | **13.1** | 13.3 |
| fill, `into_iter` over all | 26.0 | **4.9** | 6.6 | 63.6 | 20.5 | **12.8** |
| `iter` over all | 4.9 | **3.4** | 4.3 | 10.2 | 15.2 | **9.1** |
| `remove` the first, `insert` it halfway | **8.7** | 9.4 | 9.4 | **15.0** | 18.4 | 17.7 |
| `pop`, then `push` | 3.9 | 3.9 | 3.9 | **3.8** | 3.9 | 3.9 |
| fill, `retain` half | 9.1 | **8.8** | 9.0 | 57.9 | **52.5** | 57.6 |
| fill, `drain` half | 24.8 | **8.4** | 9.4 | 46.8 | **17.1** | 18.4 |
| `ArrayString`: `push` each character | 8.3 | **7.0** | 7.1 | **121.1** | 127.5 | 128.2 |
| `ArrayString`: `push_str` 4 bytes at a time | 5.3 | **4.5** | **4.5** | 66.1 | **52.1** | 66.9 |

These are the best of 28 runs on a shared cloud machine (Intel Xeon at 2.2 GHz), so small differences mean little. Most
calls take about as long as in the Rust crate. The exceptions are `into_iter` and `drain`, which take three to five times
as long: Rattle's compiler copies all 64 slots there, also the empty ones. For the same reason, filling a new vector
takes a few nanoseconds more. To read the elements, use `iter`. `bazel run //bench` also times 16 elements, and
`RUSTFLAGS="-C target-feature=+avx2" cargo run --release` in `bench/rust` times the same source.

## FAQ

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use it there.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //arrayvec:arrayvec.dev` is faster than a build and lists the
goals that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/arrayvec-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

arrayvec-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study,
change and share it. If you distribute a program that contains it, that program has to be under a compatible license,
with its source.

The interface follows [`arrayvec`](https://github.com/bluss/arrayvec), copyright (c) Ulrik Sverdrup "bluss" 2015-2023,
which is under the [MIT](licenses/arrayvec/LICENSE-MIT) or [Apache-2.0](licenses/arrayvec/LICENSE-APACHE)
license. Some lemmas and proofs come from Rattle's own library, copyright 2026 Anthropic PBC, under
[Apache-2.0](licenses/rattle/LICENSE), and a comment in `arrayvec/proofs` marks each. Their authors have no part in this
port.

[THIRD_PARTY.md](THIRD_PARTY.md) says what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
