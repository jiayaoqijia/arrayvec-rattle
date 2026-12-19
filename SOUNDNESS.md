# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**Each method does to the list of elements, or to the bytes of the text, what its contract says.** This holds for every
type of element, every `CAP` and every sequence of calls. The contracts are in [`arrayvec/src`](arrayvec/src), and use the
words of Rattle's own `Vec` and `String`.

**They end, and panic only where the contract says so.** The proof assumes that the methods of your own type and your
closures end. `Debug`, `Display`, `extend` and `collect` are left out of that. Running out of stack isn't a panic, and
ends the program.

**Elements that go are dropped.** `truncate`, `clear`, `retain` and the destructors have this in their contracts.

**A string is always UTF-8.** This is an invariant of the type. `as_str` uses it to call `from_utf8_unchecked`, whose
condition is a goal like any other. It is the only `unsafe` here.

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- No crate calls foreign code. None sets `proved = False`, lists modules as `unproved` or adds an axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| What do `Debug` and `Display` print, and what does `write!` leave in an `ArrayString`? | Tests. The contract of `write_str` says nothing of the text, but that of `try_push_str`, which it calls, does |
| Can another method lose an element without dropping it? | A test counts the drops of `Rc`s. The contracts say what the vector holds, and nothing of its empty slots |
| Does it behave as the Rust crate does? | 437,363 cases give the same answers and leave the same contents. None of them panics. The contracts say nothing of the crate |
| Can a program run out of stack? | Nothing. It ends the program, and the theorem allows that |

## What the proofs rest on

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
- The last check was of a fresh clone, but with Bazel's disk cache from earlier builds.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
