// Copyright 2026 The arrayvec-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Writes random runs of calls on an `ArrayVec` and on an `ArrayString`, with what the Rust crate's types give
// and hold after each call. No call here panics.
//
// A line is `CALL A B ITEMS = ANSWER CONTENTS`. Lists are numbers with commas between them, and `-` is an empty
// list or no answer. `new N` starts a run with a vector of the capacity N, and `text N` one with a string, whose
// ITEMS and CONTENTS are bytes.

use arrayvec::{ArrayString, ArrayVec};
use std::fmt::Write;

struct Random(u64);

impl Random {
    fn below(&mut self, limit: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % limit as u64) as usize
    }

    // Few different values, so that some are equal.
    fn items(&mut self, most: usize) -> Vec<u32> {
        let count = self.below(most + 1);
        (0..count).map(|_| self.below(6) as u32).collect()
    }

    fn character(&mut self) -> char {
        ['a', 'z', '\0', '\u{7f}', '\u{80}', 'é', '\u{7ff}', '\u{800}', '€', '\u{ffff}', '\u{10000}', '🦀']
            [self.below(12)]
    }

    fn text(&mut self, most: usize) -> String {
        let count = self.below(most + 1);
        (0..count).map(|_| self.character()).collect()
    }
}

fn shown(items: &[u32]) -> String {
    if items.is_empty() {
        return "-".to_string();
    }
    let words: Vec<String> = items.iter().map(|x| x.to_string()).collect();
    words.join(",")
}

fn bytes(text: &str) -> Vec<u32> {
    text.bytes().map(|b| b as u32).collect()
}

fn run<const N: usize>(random: &mut Random, calls: usize, out: &mut String) {
    let mut v: ArrayVec<u32, N> = ArrayVec::new();
    writeln!(out, "new {N} 0 - = - -").unwrap();
    for _ in 0..calls {
        let len = v.len();
        let (mut a, mut b) = (0, 0);
        let mut items: Vec<u32> = Vec::new();
        let mut answer: Vec<u32> = Vec::new();
        let name = match random.below(34) {
            0..=5 if len < N => {
                a = random.below(6);
                v.push(a as u32);
                "push"
            }
            6 | 7 => {
                a = random.below(6);
                match v.try_push(a as u32) {
                    Ok(()) => answer.push(0),
                    Err(error) => answer.extend([1, error.element()]),
                }
                "try_push"
            }
            8 => {
                answer.extend(v.pop());
                "pop"
            }
            9 | 10 if len < N => {
                (a, b) = (random.below(len + 1), random.below(6));
                v.insert(a, b as u32);
                "insert"
            }
            11 | 12 => {
                (a, b) = (random.below(len + 1), random.below(6));
                match v.try_insert(a, b as u32) {
                    Ok(()) => answer.push(0),
                    Err(error) => answer.extend([1, error.element()]),
                }
                "try_insert"
            }
            13 if len > 0 => {
                a = random.below(len);
                answer.push(v.remove(a));
                "remove"
            }
            14 => {
                a = random.below(len + 2);
                answer.extend(v.pop_at(a));
                "pop_at"
            }
            15 if len > 0 => {
                a = random.below(len);
                answer.push(v.swap_remove(a));
                "swap_remove"
            }
            16 => {
                a = random.below(len + 2);
                answer.extend(v.swap_pop(a));
                "swap_pop"
            }
            17 => {
                a = random.below(len + 3);
                v.truncate(a);
                "truncate"
            }
            18 if random.below(4) == 0 => {
                v.clear();
                "clear"
            }
            19 | 20 => {
                // It changes the elements that it keeps.
                a = random.below(3);
                v.retain(|x| {
                    *x = (*x + 1) % 6;
                    *x as usize % 3 != a
                });
                "retain"
            }
            21 | 22 => {
                a = random.below(len + 1);
                b = a + random.below(len - a + 1);
                answer.extend(v.drain(a..b));
                "drain"
            }
            23 => {
                // It takes up to two from each end, and drops the rest.
                a = random.below(len + 1);
                b = a + random.below(len - a + 1);
                let mut left = v.drain(a..b);
                for _ in 0..2 {
                    answer.push(left.len() as u32);
                    answer.extend(left.next());
                    answer.extend(left.next_back());
                }
                drop(left);
                "drain_ends"
            }
            24 => {
                items = random.items(N - len);
                v.extend(items.iter().copied());
                "extend"
            }
            25 => {
                items = random.items(N);
                v = items.iter().copied().collect();
                "collect"
            }
            26 | 27 => {
                items = random.items(N - len + 2);
                answer.push(v.try_extend_from_slice(&items).is_err() as u32);
                "try_extend_from_slice"
            }
            28 => {
                let mut left = v.clone().into_iter();
                loop {
                    answer.push(left.len() as u32);
                    let Some(x) = left.next() else { break };
                    answer.push(x);
                    let rest = left.clone();
                    answer.extend(rest.as_slice());
                    let Some(x) = left.next_back() else { break };
                    answer.push(x);
                }
                "into_iter"
            }
            29 => {
                match v.clone().into_inner() {
                    Ok(array) => {
                        answer.push(1);
                        answer.extend(array);
                    }
                    Err(same) => {
                        answer.push(0);
                        answer.extend(same);
                    }
                }
                "into_inner"
            }
            30 if random.below(3) == 0 => {
                answer.extend(v.take());
                "take"
            }
            31 => {
                items = random.items(N);
                let other: ArrayVec<u32, N> = items.iter().copied().collect();
                answer.extend([(v == other) as u32, (v < other) as u32, (v.cmp(&other) as i32 + 1) as u32]);
                "compare"
            }
            32 => {
                items = random.items(N + 2);
                match ArrayVec::try_from(&items[..]) {
                    Ok(made) => {
                        v = made;
                        answer.push(0);
                    }
                    Err(_) => answer.push(1),
                }
                "try_from"
            }
            _ => {
                v.reverse();
                answer.extend([v.capacity() as u32, v.remaining_capacity() as u32, v.is_full() as u32]);
                "reverse"
            }
        };
        writeln!(out, "{name} {a} {b} {} = {} {}", shown(&items), shown(&answer), shown(&v)).unwrap();
    }
}

fn run_text<const N: usize>(random: &mut Random, calls: usize, out: &mut String) {
    let mut s: ArrayString<N> = ArrayString::new();
    writeln!(out, "text {N} 0 - = - -").unwrap();
    for _ in 0..calls {
        let len = s.len();
        let mut a = 0;
        let mut text: Vec<u32> = Vec::new();
        let mut answer: Vec<u32> = Vec::new();
        // Where a character starts, or the text ends.
        let starts: Vec<usize> = s.char_indices().map(|(i, _)| i).chain([len]).collect();
        let name = match random.below(20) {
            0..=3 => {
                let c = random.character();
                a = c as usize;
                match s.try_push(c) {
                    Ok(()) => answer.push(0),
                    Err(error) => answer.extend([1, error.element() as u32]),
                }
                "text_try_push"
            }
            4 | 5 => {
                let c = random.character();
                if c.len_utf8() > N - len {
                    continue;
                }
                a = c as usize;
                s.push(c);
                "text_push"
            }
            6..=8 => {
                let more = random.text(3);
                text = bytes(&more);
                match s.try_push_str(&more) {
                    Ok(()) => answer.push(0),
                    Err(error) => {
                        answer.push(1);
                        answer.extend(bytes(error.element()));
                    }
                }
                "text_try_push_str"
            }
            9 => {
                let more = random.text(2);
                if more.len() > N - len {
                    continue;
                }
                text = bytes(&more);
                s.push_str(&more);
                "text_push_str"
            }
            10 | 11 => {
                answer.extend(s.pop().map(|c| c as u32));
                "text_pop"
            }
            12 => {
                a = if random.below(4) == 0 { len + random.below(3) } else { starts[random.below(starts.len())] };
                s.truncate(a);
                "text_truncate"
            }
            13 | 14 if len > 0 => {
                a = starts[random.below(starts.len() - 1)];
                answer.push(s.remove(a) as u32);
                "text_remove"
            }
            15 if random.below(4) == 0 => {
                s.clear();
                "text_clear"
            }
            16 => {
                let all = random.text(6);
                text = bytes(&all);
                match ArrayString::from(&all) {
                    Ok(made) => {
                        s = made;
                        answer.push(0);
                    }
                    Err(error) => {
                        answer.push(1);
                        answer.extend(bytes(error.element()));
                    }
                }
                "text_from"
            }
            17 => {
                // The start of a text, so it may end inside a character, and sometimes with a wrong byte.
                let mut array = [0u8; N];
                for (slot, byte) in array.iter_mut().zip(random.text(N).bytes()) {
                    *slot = byte;
                }
                if N > 0 && random.below(4) == 0 {
                    array[random.below(N)] = random.below(256) as u8;
                }
                text = array.iter().map(|b| *b as u32).collect();
                match ArrayString::from_byte_string(&array) {
                    Ok(made) => {
                        s = made;
                        answer.push(0);
                    }
                    Err(error) => {
                        answer.extend([1, error.valid_up_to() as u32, error.error_len().unwrap_or(0) as u32]);
                    }
                }
                "text_from_byte_string"
            }
            18 => {
                let more = random.text(3);
                text = bytes(&more);
                answer.push(s.write_str(&more).is_err() as u32);
                "text_write"
            }
            _ => {
                let all: String = random.text(3).chars().scan(0, |n, c| {
                    *n += c.len_utf8();
                    (*n <= N).then_some(c)
                }).collect();
                text = bytes(&all);
                let other = ArrayString::<N>::from(&all).unwrap();
                answer.extend([(s == other) as u32, (s < other) as u32, (s.cmp(&other) as i32 + 1) as u32]);
                answer.extend([s.capacity() as u32, s.remaining_capacity() as u32, s.is_full() as u32]);
                "text_compare"
            }
        };
        writeln!(out, "{name} {a} 0 {} = {} {}", shown(&text), shown(&answer), shown(&bytes(&s))).unwrap();
    }
}

fn main() {
    let mut random = Random(0x9E37_79B9_7F4A_7C15);
    let mut out = String::new();
    for _ in 0..1500 {
        run::<0>(&mut random, 10, &mut out);
        run::<1>(&mut random, 20, &mut out);
        run::<4>(&mut random, 40, &mut out);
        run::<8>(&mut random, 40, &mut out);
        run::<16>(&mut random, 60, &mut out);
        run_text::<0>(&mut random, 10, &mut out);
        run_text::<3>(&mut random, 30, &mut out);
        run_text::<8>(&mut random, 40, &mut out);
        run_text::<20>(&mut random, 40, &mut out);
    }
    print!("{out}");
}
