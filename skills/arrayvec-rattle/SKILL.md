---
name: arrayvec-rattle
description: "Use arrayvec-rattle, a proved `ArrayVec<T, CAP>` and `ArrayString<CAP>` for Rattle: a vector and a string with a fixed capacity that never use the heap. Use when Rattle code (.rt files) needs a bounded list or text in place, when porting Rust code that uses the `arrayvec` crate, or when a proof has to say what such a vector holds."
license: GPL-3.0-only
---

# arrayvec-rattle

An `ArrayVec<T, CAP>` holds up to `CAP` elements in the value itself, and an `ArrayString<CAP>` text of up to `CAP` bytes.
Their contracts are proved, so your own proofs can build on them.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `arrayvec-rattle`. If there is none, clone
   `https://github.com/jiayaoqijia/arrayvec-rattle.git` beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "arrayvec_rattle")
   local_path_override(module_name = "arrayvec_rattle", path = "../arrayvec-rattle")
   ```

3. Add `"@arrayvec_rattle//arrayvec"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.

[`example`](../../example) is a whole program with contracts and their proofs. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use arrayvec::{ArrayString, ArrayVec};

let mut v: ArrayVec<u32, 4> = ArrayVec::new();
v.extend([3, 1, 4]);
v.push(1);                                // panics if it is full
let refused = v.try_push(5);              // Err, and refused.unwrap_err().element() is 5
let first = v.remove(0);
for x in v.drain(1..) { }                 // gone from v at once
v.retain(|x| *x > 1);

let mut s: ArrayString<8> = ArrayString::new();
s.push_str("naïve");                      // 6 bytes
let refused = s.try_push_str("té");       // Err, since 3 more don't fit, and s is as before
```

- **A fallible twin for each call that panics**: `push` and `try_push`, `insert` and `try_insert`, `remove` and `pop_at`,
  `swap_remove` and `swap_pop`, `push_str` and `try_push_str`. `try_insert` still panics for an index past the end.
- **`extend` and `collect` panic** if there are too many elements, as in the Rust crate. Use `try_extend_from_slice` or
  `try_from` to get an error.
- **`drain` gives an iterator of its own** that doesn't borrow the vector. The elements are gone at once, even if you
  never use the iterator.
- **All methods of slices and `&str`** work through `Deref`.
- **Missing**: `as_mut_str`, `set_len` and the other functions on raw memory, `new_const`, `Copy` for `ArrayString`, and the
  comparison of a string with a `&str`. Write `s.as_str() == "text"`.

## Prove with it

A contract sees an `ArrayVec<T, CAP>` as the list of its elements, just as it sees a `Vec`, and an `ArrayString` as the list
of its bytes. The length is never more than `CAP`, and a proof learns this from `v.len()` or `v.capacity()`, whose
contracts have the clause `fits`.

| Call | What it ensures |
|:--|:--|
| `push(x)` | `self.new ≡ self.old ++ [ x ]`, and `length self.old < CAP` |
| `try_push(x)` | By cases: `Ok _ ↦` it was added, `Err refused ↦` the length is `CAP`, `refused ≡ x` and nothing changed |
| `pop()` | `result ≡ get_elem? self.old (length self.old - 1)`, and `self.new ≡ take (length self.old - 1) self.old` |
| `insert(i, x)` | `self.new ≡ take i self.old ++ (x ∷ drop i self.old)` |
| `remove(i)` | `HasAt self.old i result`, and `self.new ≡ take i self.old ++ drop (i + 1) self.old` |
| `truncate(n)` | `self.new ≡ take n self.old` |
| `s.push(c)` | `self.new ≡ self.old ++ encode c` |

A function that never panics has to show it. This one asks for the length first, and the default tactic proves it
alone:

```rattle
#[total]
pub fn record(last: &mut ArrayVec<u32, 8>, reading: u32)
    ensures { last.new ≡ specs.last_of 8 (last.old ++ [ reading ]) }
{
    if last.len() == last.capacity() {
        last.remove(0);
    }
    last.push(reading);
}
```

Here `last_of count items = drop (length items - count) items` is in the program's `specs/Lib.antt`.

`retain` says that the closure was called for each element in turn, and which ones stayed. For a closure that only looks
at its element, `kept_by` from `Rattle.arrayvec.specs.Lemmas` turns that into `passing test items`, the elements that
pass a test. [`example/proofs/Lib.antt`](../../example/proofs/Lib.antt) does this for a function that drops the odd
numbers:

```antt
from Rattle.arrayvec.specs.Lemmas {𝓁} use kept_by
from Rattle.example.crate.closures {𝓁} use keep_even-closure-1-FnMut-members as is_even

pub keep_even-returns : needs.keep_even-returns-goal
keep_even-returns known =
    kept_by {gives = (is_even _).post} _ known.args.readings.old known.args.readings.new
      known.retain.ensures.retains (λ x. eqb (x % 2) 0) (λ _ _ _ _ gave. (gave.lower.self-returns, gave.lower.end-x))
```

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes about half an hour on 8 cores.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
