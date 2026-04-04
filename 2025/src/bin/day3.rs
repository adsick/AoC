use std::fs::read_to_string;

fn solve(input: &str, digits: usize) -> u64 {
    let mut sum: u64 = 0;

    for l in input.lines() {
        let len = l.len();
        let mut start = 0;
        let mut jolt = 0;
        for remaining in (0..digits).rev() {
            let slice = &l[start..len - remaining];
            let mut max = 0;
            let mut max_i = 0;

            for (i, n) in slice.chars().map(|c| c as u32 - 48).enumerate() {
                if n > max {
                    max = n;
                    max_i = start + i;
                }
            }
            start = max_i + 1;

            jolt += max as u64 * 10u64.pow(remaining as u32);
        }
        sum += jolt;
    }
    sum
}

fn main() {
    let input = read_to_string("input/day3.txt").unwrap();
    println!("sum b: {}", solve(&input, 2));
    println!("sum b: {}", solve(&input, 12));
}
