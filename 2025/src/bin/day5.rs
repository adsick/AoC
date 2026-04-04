use std::{fs::read_to_string, ops::RangeInclusive};

fn solve_a(input: &str) {
    let (ranges, values) = input.split_once("\n\n").unwrap();
    let mut index: Vec<RangeInclusive<u64>> = Vec::new();
    let mut c = 0;

    for r in ranges.lines() {
        let (start, end) = r.split_once('-').unwrap();
        let range = RangeInclusive::new(start.parse().unwrap(), end.parse().unwrap());

        index.push(range);
    }

    for v in values.lines() {
        let value = v.parse().unwrap();

        for r in index.iter() {
            if r.contains(&value) {
                // println!("{value} is fresh");
                c += 1;
                break;
            }
        }
    }

    println!("answer a: {c}");
}

fn intersects(r1: &RangeInclusive<u64>, r2: &RangeInclusive<u64>) -> bool {
    !(r1.end() < r2.start() || r1.start() > r2.end())
}

fn merge(r1: &RangeInclusive<u64>, r2: &RangeInclusive<u64>) -> RangeInclusive<u64> {
    RangeInclusive::new(*r1.start().min(r2.start()), *r1.end().max(r2.end()))
}

fn solve_b(input: &str) {
    let (ranges, _) = input.split_once("\n\n").unwrap();
    let mut index: Vec<RangeInclusive<u64>> = Vec::new();

    let mut c = 0;

    for r in ranges.lines() {
        let (start, end) = r.split_once('-').unwrap();
        let mut range = RangeInclusive::new(start.parse().unwrap(), end.parse().unwrap());
        let mut pos = 0;

        index.retain_mut(|r| {
            if intersects(r, &range) {
                range = merge(r, &range);
                false
            } else {
                pos += 1;
                true
            }
        });

        index.insert(pos, range);
    }

    println!();

    println!("index: ");
    for r in index {
        println!("{r:?}");
        c += r.count();
    }

    if c >= 358972987438930 {
        println!("TOO HIGH")
    }
    println!("answer b: {c}");
}

fn main() {
    let input = read_to_string("input/day5.txt").unwrap();
    solve_b(&input);
}
