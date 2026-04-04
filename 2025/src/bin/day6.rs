use std::fs::read_to_string;

fn solve_b(input: &str) -> u128 {
    let mut lines = input.lines();

    let mut mat: Vec<u64> = vec![0; 4100];
    let mut cur = ' ';

    let ops_line = lines.next_back().unwrap();
    println!("{ops_line}");

    // padding at the end is a bit of a hack
    for (i, c) in ops_line.chars().chain("            ".chars()).enumerate() {
        match (cur, c) {
            (_, '*') => {
                mat[i] = 2;
                cur = '*'
            }
            ('*', ' ') => {
                mat[i] = 1;
                cur = '*'
            }
            _ => {
                mat[i.saturating_sub(1)] = 0;
                cur = '+';
            }
        }
        print!("{}", mat[i]);
    }

    println!();

    // let mut ops = ops.iter();
    let mut d: Vec<u64> = vec![0; 4100];

    for l in lines {
        for (i, c) in l.chars().enumerate() {
            if !c.is_ascii_whitespace() {
                d[i] = d[i] * 10 + c.to_digit(10).unwrap() as u64;
            }
        }
    }

    let mut sum: u128 = 0;
    let mut buf: u128 = 0;
    let mut prev = 0;
    for (i, el) in d.iter().enumerate() {
        let el = *el as u128;
        let mut was_zero = false;
        match (mat[i], prev) {
            (2, _) => {
                sum += buf;
                buf = el
            }
            (1, 1) | (1, 2) => {
                if el > 0 {
                    buf *= el
                } else {
                    print!("Z");
                    was_zero = true;
                }
            }
            (0, 1) => {
                // println!("{i} add buf: {buf}");
                sum += buf + el;
                buf = 0
            }

            (0, 0) => {
                sum += el;
            }
            what => print!("W"),
        }
        if !was_zero {
            print!(" ");
        }
        prev = mat[i];
    }
    // println!();
    // println!("buf: {buf}");

    sum += buf;
    
    println!();

    // let sum = lines
    //     .reduce(|mut acc, e| {
    //         acc.iter_mut().zip(e).for_each(|(a, e)| a.add_stack(e));
    //         acc
    //     })
    //     .unwrap()
    //     .iter()
    //     .map(|s| {
    //         dbg!(s);
    //         let op = ops.next().unwrap();
    //         let sum: u64 = match op {
    //             '+' => s.cols.iter().copied().sum(),
    //             '*' => s.cols.iter().copied().product(),
    //             _ => panic!(),
    //         };
    //         println!("{op}: {sum}");
    //         sum
    //     })
    //     .sum::<u64>();

    if sum <= 3555318982383 {
        println!("TOO LOW");
    }

    sum
}

fn main() {
    let input = read_to_string("input/day6.txt").unwrap();
    println!("b: {}", solve_b(&input));
}
