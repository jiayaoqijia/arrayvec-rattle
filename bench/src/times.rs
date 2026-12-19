// Copyright 2026 The arrayvec-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times a vector with room for 64 numbers, and a string with room for 64 bytes. This file also compiles against
// the Rust crate `arrayvec`, with which it compares: see README.md.

use arrayvec::{ArrayString, ArrayVec};
use std::hint::black_box;
use std::time::Instant;

type Numbers = ArrayVec<u32, 64>;

// The best of a few runs, each of which does `rounds` rounds.
fn report<F: FnMut(usize) -> usize>(name: &str, size: usize, mut run: F) {
    let rounds = 40_000_000 / (size + 20);
    let mut best = u64::MAX;
    for _ in 0..7 {
        let start = Instant::now();
        black_box(run(rounds));
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    let tenths = best * 10 / rounds as u64;
    println!("{:<34} {:>3} {:>6}.{} ns", name, size, tenths / 10, tenths % 10);
}

pub fn all() {
    for size in [4, 16, 64] {
        let mut items: Vec<u32> = Vec::new();
        for i in 0..size {
            items.push((i * 7 % 13) as u32);
        }
        let items: &[u32] = &items;
        // Rattle checks a `+` here and a Rust release build doesn't, so the loops add without a check.
        report("push each", size, |rounds| {
            let mut sum: usize = 0;
            for _ in 0..rounds {
                let mut v = Numbers::new();
                for x in black_box(items) {
                    v.push(*x);
                }
                sum = sum.wrapping_add(black_box(&v).len());
            }
            sum
        });
        report("try_extend_from_slice", size, |rounds| {
            let mut sum: usize = 0;
            for _ in 0..rounds {
                let mut v = Numbers::new();
                let _ = v.try_extend_from_slice(black_box(items));
                sum = sum.wrapping_add(black_box(&v).len());
            }
            sum
        });
        report("clone", size, |rounds| {
            let mut v = Numbers::new();
            let _ = v.try_extend_from_slice(items);
            let mut sum: usize = 0;
            for _ in 0..rounds {
                sum = sum.wrapping_add(black_box(&black_box(&v).clone()).len());
            }
            sum
        });
        report("fill, into_iter, add", size, |rounds| {
            let mut sum: usize = 0;
            for _ in 0..rounds {
                let mut v = Numbers::new();
                let _ = v.try_extend_from_slice(black_box(items));
                for x in v {
                    sum = sum.wrapping_add(x as usize);
                }
            }
            sum
        });
        report("iter, add", size, |rounds| {
            let mut v = Numbers::new();
            let _ = v.try_extend_from_slice(items);
            let mut sum: usize = 0;
            for _ in 0..rounds {
                for x in black_box(&v) {
                    sum = sum.wrapping_add(*x as usize);
                }
            }
            sum
        });
        report("remove the first, insert halfway", size, |rounds| {
            let mut v = Numbers::new();
            let _ = v.try_extend_from_slice(items);
            for _ in 0..rounds {
                let x = v.remove(black_box(0));
                v.insert(black_box(size / 2), x);
            }
            v.len()
        });
        report("pop, then push", size, |rounds| {
            let mut v = Numbers::new();
            let _ = v.try_extend_from_slice(items);
            for _ in 0..rounds {
                if let Some(x) = black_box(&mut v).pop() {
                    v.push(x);
                }
            }
            v.len()
        });
        report("fill, retain half", size, |rounds| {
            let mut sum: usize = 0;
            for _ in 0..rounds {
                let mut v = Numbers::new();
                let _ = v.try_extend_from_slice(black_box(items));
                v.retain(|x| *x % 2 == 0);
                sum = sum.wrapping_add(black_box(&v).len());
            }
            sum
        });
        report("fill, drain half", size, |rounds| {
            let mut sum: usize = 0;
            for _ in 0..rounds {
                let mut v = Numbers::new();
                let _ = v.try_extend_from_slice(black_box(items));
                for x in v.drain(size / 4..size * 3 / 4) {
                    sum = sum.wrapping_add(x as usize);
                }
                sum = sum.wrapping_add(black_box(&v).len());
            }
            sum
        });
        report("string: push each character", size, |rounds| {
            let mut sum: usize = 0;
            for _ in 0..rounds {
                let mut s: ArrayString<64> = ArrayString::new();
                for _ in 0..size {
                    s.push(black_box('x'));
                }
                sum = sum.wrapping_add(black_box(&s).len());
            }
            sum
        });
        report("string: push_str 4 bytes at a time", size, |rounds| {
            let mut sum: usize = 0;
            for _ in 0..rounds {
                let mut s: ArrayString<64> = ArrayString::new();
                for _ in 0..size / 4 {
                    s.push_str(black_box("abcd"));
                }
                sum = sum.wrapping_add(black_box(&s).len());
            }
            sum
        });
    }
}
