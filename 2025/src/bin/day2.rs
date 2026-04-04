use std::{
    fs::{File, read_to_string},
    iter::repeat,
    ops::{Range, RangeInclusive},
};

fn parse_range(s: &str) -> RangeInclusive<u64> {
    // println!("{s}");
    let (left, right) = s.split_once('-').unwrap();
    left.parse().unwrap()..=right.trim_end().parse().unwrap()
}

fn digits(n: &u64) -> Vec<u8> {
    let mut n = *n;
    let mut res = vec![];
    while n > 0 {
        res.push((n % 10) as u8);
        n /= 10;
    }
    // reversed but doesn't matter here
    res
}

fn is_invalid_a(n: &u64) -> bool {
    let d = digits(n);

    if d.len() % 2 == 1 {
        return false;
    }

    let (d1, d2) = d.split_at(d.len() / 2);

    let yes = d1 == d2;
    // if yes {
    //     println!("{n}");
    // }
    yes
}

fn solve_a(input: &str) -> u64 {
    input
        .split(",")
        .map(parse_range)
        .flatten()
        .filter(is_invalid_a)
        .sum()
}

// fn d_to_n(d: &[u8]) -> u64 {
//     let mut res = 0;
//     for d in d {

//     }
// }

fn is_invalid_b(n: &u64) -> bool {
    let d = digits(n);
    let dl = d.len();
    for i in 1..=d.len() / 2 {
        // let mut cs = d.chunks_exact(i);
        // println!("{:?}", cs.collect::<Vec<_>>());

        if dl % i > 0 {
            continue;
        }

        let mut cs = d.chunks_exact(i);

        let first = cs.next().unwrap();

        let yes = cs.all(|c| c == first);

        if yes {
            // println!("first: {first:?}, {n}");
            return yes;
        }
    }

    false
}

fn solve_b(input: &str) -> u64 {
    input
        .split(",")
        .map(parse_range)
        .flatten()
        .filter(is_invalid_b)
        .sum()
}

fn main() {
    let input = read_to_string("input/day2.txt").unwrap();
    let mut input = input.split("\n");
    let input1 = input.next().unwrap();
    let input2 = input.next().unwrap();

    // let res1 = solve_a(input1);
    // let res2 = solve_a(input2);

    // println!("a: res1: {res1}, res2: {res2}");

    is_invalid_b(&21212);
    is_invalid_b(&121212);

    let res1 = solve_b(input1);
    let res2 = solve_b(input2);

    println!("b: res1: {res1}");
    println!("b: res2: {res2}");
}
