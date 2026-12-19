// Copyright 2026 The arrayvec-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Replays the runs of calls in the files named on the command line, which tests/oracle wrote. It compares
// what each call gives and leaves with what the Rust crate's types gave and had.

use arrayvec::{ArrayString, ArrayVec};
use std::cmp::Ordering;
use std::fmt::Write;
use std::rc::Rc;

struct Call<'a> {
    name: &'a [u8],
    a: usize,
    b: usize,
    items: Vec<u32>,
    answer: Vec<u32>,
    left: Vec<u32>,
}

fn number(shown: &[u8]) -> usize {
    let mut n = 0;
    for &c in shown {
        n = n * 10 + (c - b'0') as usize;
    }
    n
}

fn numbers(shown: &[u8]) -> Vec<u32> {
    let mut all: Vec<u32> = Vec::new();
    if shown == b"-" {
        return all;
    }
    let mut start = 0;
    let mut i = 0;
    while i <= shown.len() {
        if i == shown.len() || shown[i] == b',' {
            all.push(number(&shown[start..i]) as u32);
            start = i + 1;
        }
        i += 1;
    }
    all
}

// The words of a line.
fn words(line: &[u8]) -> Vec<&[u8]> {
    let mut all: Vec<&[u8]> = Vec::new();
    let mut start = 0;
    let mut i = 0;
    while i <= line.len() {
        if i == line.len() || line[i] == b' ' {
            all.push(&line[start..i]);
            start = i + 1;
        }
        i += 1;
    }
    all
}

fn call_of<'a>(line: &'a [u8]) -> Call<'a> {
    let w = words(line);
    Call {
        name: w[0],
        a: number(w[1]),
        b: number(w[2]),
        items: numbers(w[3]),
        answer: numbers(w[5]),
        left: numbers(w[6]),
    }
}

fn order(order: Ordering) -> u32 {
    match order {
        Ordering::Less => 0,
        Ordering::Equal => 1,
        Ordering::Greater => 2,
    }
}

fn do_call<const N: usize>(v: &mut ArrayVec<u32, N>, call: &Call) -> Vec<u32> {
    let mut answer: Vec<u32> = Vec::new();
    let (name, a, b) = (call.name, call.a, call.b);
    if name == b"new" {
        *v = ArrayVec::new();
    } else if name == b"push" {
        v.push(a as u32);
    } else if name == b"try_push" {
        match v.try_push(a as u32) {
            Ok(()) => answer.push(0),
            Err(error) => answer.extend([1, error.element()]),
        }
    } else if name == b"pop" {
        answer.extend(v.pop());
    } else if name == b"insert" {
        v.insert(a, b as u32);
    } else if name == b"try_insert" {
        match v.try_insert(a, b as u32) {
            Ok(()) => answer.push(0),
            Err(error) => answer.extend([1, error.element()]),
        }
    } else if name == b"remove" {
        answer.push(v.remove(a));
    } else if name == b"pop_at" {
        answer.extend(v.pop_at(a));
    } else if name == b"swap_remove" {
        answer.push(v.swap_remove(a));
    } else if name == b"swap_pop" {
        answer.extend(v.swap_pop(a));
    } else if name == b"truncate" {
        v.truncate(a);
    } else if name == b"clear" {
        v.clear();
    } else if name == b"retain" {
        v.retain(|x: &mut u32| {
            *x = (*x + 1) % 6;
            *x as usize % 3 != a
        });
    } else if name == b"drain" {
        for x in v.drain(a..b) {
            answer.push(x);
        }
    } else if name == b"drain_ends" {
        let mut left = v.drain(a..b);
        for _ in 0..2 {
            answer.push(left.len() as u32);
            answer.extend(left.next());
            answer.extend(left.next_back());
        }
    } else if name == b"extend" {
        v.extend(call.items.clone());
    } else if name == b"collect" {
        *v = call.items.iter().copied().collect();
    } else if name == b"try_extend_from_slice" {
        answer.push(v.try_extend_from_slice(&call.items).is_err() as u32);
    } else if name == b"into_iter" {
        let mut left = v.clone().into_iter();
        loop {
            answer.push(left.len() as u32);
            let Some(x) = left.next() else { break };
            answer.push(x);
            let rest = left.clone();
            for x in rest.as_slice() {
                answer.push(*x);
            }
            let Some(x) = left.next_back() else { break };
            answer.push(x);
        }
    } else if name == b"into_inner" {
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
    } else if name == b"take" {
        answer.extend(v.take());
    } else if name == b"compare" {
        let other: ArrayVec<u32, N> = call.items.iter().copied().collect();
        answer.extend([(*v == other) as u32, (*v < other) as u32, order((*v).cmp(&other))]);
    } else if name == b"try_from" {
        let items: &[u32] = &call.items;
        match ArrayVec::try_from(items) {
            Ok(made) => {
                *v = made;
                answer.push(0);
            }
            Err(_) => answer.push(1),
        }
    } else if name == b"reverse" {
        v.reverse();
        answer.extend([v.capacity() as u32, v.remaining_capacity() as u32, v.is_full() as u32]);
    } else {
        panic!("no such call");
    }
    answer
}

fn passes<const N: usize>(v: &mut ArrayVec<u32, N>, call: &Call) -> bool {
    let answer = do_call(v, call);
    let mut seen: Vec<u32> = Vec::new();
    for x in &*v {
        seen.push(*x);
    }
    answer == call.answer
        && v.as_slice() == call.left.as_slice()
        && seen == call.left
        && v.len() == call.left.len()
        && v.is_empty() == call.left.is_empty()
        && v.capacity() == N
}

fn text_of(bytes: &[u32]) -> String {
    let mut all: Vec<u8> = Vec::new();
    for b in bytes {
        all.push(*b as u8);
    }
    String::from_utf8(all).unwrap()
}

fn add_bytes(answer: &mut Vec<u32>, text: &str) {
    for b in text.as_bytes() {
        answer.push(*b as u32);
    }
}

fn do_text<const N: usize>(s: &mut ArrayString<N>, call: &Call) -> Vec<u32> {
    let mut answer: Vec<u32> = Vec::new();
    let (name, a) = (call.name, call.a);
    if name == b"text" {
        *s = ArrayString::new();
    } else if name == b"text_try_push" {
        match s.try_push(char::from_u32(a as u32).unwrap()) {
            Ok(()) => answer.push(0),
            Err(error) => answer.extend([1, error.element() as u32]),
        }
    } else if name == b"text_push" {
        s.push(char::from_u32(a as u32).unwrap());
    } else if name == b"text_try_push_str" {
        match s.try_push_str(&text_of(&call.items)) {
            Ok(()) => answer.push(0),
            Err(error) => {
                answer.push(1);
                add_bytes(&mut answer, error.element());
            }
        }
    } else if name == b"text_push_str" {
        s.push_str(&text_of(&call.items));
    } else if name == b"text_pop" {
        if let Some(c) = s.pop() {
            answer.push(c as u32);
        }
    } else if name == b"text_truncate" {
        s.truncate(a);
    } else if name == b"text_remove" {
        answer.push(s.remove(a) as u32);
    } else if name == b"text_clear" {
        s.clear();
    } else if name == b"text_from" {
        match ArrayString::from(&text_of(&call.items)) {
            Ok(made) => {
                *s = made;
                answer.push(0);
            }
            Err(error) => {
                answer.push(1);
                add_bytes(&mut answer, error.element());
            }
        }
    } else if name == b"text_from_byte_string" {
        let mut array = [0u8; N];
        for i in 0..N {
            array[i] = call.items[i] as u8;
        }
        match ArrayString::from_byte_string(&array) {
            Ok(made) => {
                *s = made;
                answer.push(0);
            }
            Err(error) => {
                answer.extend([1, error.valid_up_to() as u32, error.error_len().unwrap_or(0) as u32]);
            }
        }
    } else if name == b"text_write" {
        answer.push(s.write_str(&text_of(&call.items)).is_err() as u32);
    } else if name == b"text_compare" {
        let other: ArrayString<N> = ArrayString::from(&text_of(&call.items)).unwrap();
        answer.extend([(*s == other) as u32, (*s < other) as u32, order((*s).cmp(&other))]);
        answer.extend([s.capacity() as u32, s.remaining_capacity() as u32, s.is_full() as u32]);
    } else {
        panic!("no such call");
    }
    answer
}

fn text_passes<const N: usize>(s: &mut ArrayString<N>, call: &Call) -> bool {
    let answer = do_text(s, call);
    let mut seen: Vec<u32> = Vec::new();
    add_bytes(&mut seen, s.as_str());
    answer == call.answer
        && seen == call.left
        && s.as_bytes().len() == call.left.len()
        && s.len() == call.left.len()
        && s.is_empty() == call.left.is_empty()
        && s.capacity() == N
}

fn replay(data: &[u8]) -> (usize, usize) {
    let mut v0: ArrayVec<u32, 0> = ArrayVec::new();
    let mut v1: ArrayVec<u32, 1> = ArrayVec::new();
    let mut v4: ArrayVec<u32, 4> = ArrayVec::new();
    let mut v8: ArrayVec<u32, 8> = ArrayVec::new();
    let mut v16: ArrayVec<u32, 16> = ArrayVec::new();
    let mut s0: ArrayString<0> = ArrayString::new();
    let mut s3: ArrayString<3> = ArrayString::new();
    let mut s8: ArrayString<8> = ArrayString::new();
    let mut s20: ArrayString<20> = ArrayString::new();
    let (mut size, mut is_text, mut passed, mut failed) = (0, false, 0, 0);
    let mut start = 0;
    let mut i = 0;
    while i < data.len() {
        if data[i] == b'\n' {
            let line = &data[start..i];
            let call = call_of(line);
            if call.name == b"new" || call.name == b"text" {
                size = call.a;
                is_text = call.name == b"text";
            }
            let ok = match (is_text, size) {
                (false, 0) => passes(&mut v0, &call),
                (false, 1) => passes(&mut v1, &call),
                (false, 4) => passes(&mut v4, &call),
                (false, 8) => passes(&mut v8, &call),
                (false, _) => passes(&mut v16, &call),
                (true, 0) => text_passes(&mut s0, &call),
                (true, 3) => text_passes(&mut s3, &call),
                (true, 8) => text_passes(&mut s8, &call),
                (true, _) => text_passes(&mut s20, &call),
            };
            if ok {
                passed += 1;
            } else {
                failed += 1;
                if failed <= 10 {
                    println!("failed: {}", String::from_utf8_lossy(line));
                }
            }
            start = i + 1;
        }
        i += 1;
    }
    (passed, failed)
}

// Counts the clones of an `Rc` that are alive, so a value that is dropped twice or never shows.
fn counts() {
    let one = Rc::new(7u32);
    {
        let mut v: ArrayVec<Rc<u32>, 10> = ArrayVec::new();
        for _ in 0..10 {
            v.push(one.clone());
        }
        assert!(Rc::strong_count(&one) == 11);
        let refused = v.try_push(one.clone());
        assert!(refused.is_err() && Rc::strong_count(&one) == 12);
        drop(refused);
        v.truncate(8);
        assert!(Rc::strong_count(&one) == 9);
        drop(v.remove(2));
        drop(v.swap_remove(0));
        assert!(Rc::strong_count(&one) == 7);
        v.insert(3, one.clone());
        let copy = v.clone();
        assert!(Rc::strong_count(&one) == 15);
        drop(copy);
        assert!(Rc::strong_count(&one) == 8);

        let mut left = v.drain(1..6);
        assert!(v.len() == 2);
        drop(left.next());
        drop(left.next_back());
        assert!(Rc::strong_count(&one) == 6);
        drop(left);
        assert!(Rc::strong_count(&one) == 3);

        for _ in 0..4 {
            v.push(one.clone());
        }
        let mut index = 0;
        v.retain(|_: &mut Rc<u32>| {
            index += 1;
            index % 2 == 0
        });
        assert!(v.len() == 3);
        assert!(Rc::strong_count(&one) == 4);

        let v = v.into_inner().unwrap_err();
        assert!(Rc::strong_count(&one) == 4);
        let mut all = v.into_iter();
        assert!(all.next().is_some());
        let copy = all.clone();
        assert!(copy.len() == 2 && Rc::strong_count(&one) == 5);
    }
    assert!(Rc::strong_count(&one) == 1);
    let full: ArrayVec<Rc<u32>, 2> = ArrayVec::from([one.clone(), one.clone()]);
    let array = full.into_inner().unwrap();
    assert!(Rc::strong_count(&one) == 3);
    drop(array);
    assert!(Rc::strong_count(&one) == 1);
}

// Writing bytes stops at the capacity, and formatting fails there.
fn writes() {
    let mut bytes: ArrayVec<u8, 5> = ArrayVec::new();
    assert!(std::io::Write::write(&mut bytes, b"abc").unwrap() == 3);
    assert!(std::io::Write::write(&mut bytes, b"defg").unwrap() == 2);
    assert!(std::io::Write::write(&mut bytes, b"h").unwrap() == 0);
    assert!(bytes.as_slice() == b"abcde");

    let mut line: ArrayString<6> = ArrayString::new();
    assert!(write!(line, "{}-{}", 12, 34).is_ok());
    assert!(write!(line, "{}", 567).is_err());
    assert!(line.as_str() == "12-34");
    assert!(ArrayString::<4>::zero_filled().as_bytes() == &[0, 0, 0, 0]);
    let words: ArrayVec<&str, 4> = ["a", "b"].into_iter().collect();
    assert!(format!("{words:?} {line:?} {line}") == "[\"a\", \"b\"] \"12-34\" 12-34");
}

fn main() {
    counts();
    writes();
    let (mut passed, mut failed) = (0, 0);
    for path in std::env::args().skip(1) {
        let data = std::fs::read(&path).unwrap();
        let (p, f) = replay(&data);
        passed += p;
        failed += f;
    }
    println!("{passed} passed, {failed} failed");
    if passed == 0 || failed > 0 {
        std::process::exit(1);
    }
}
