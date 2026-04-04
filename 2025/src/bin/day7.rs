use std::fs::read_to_string;

fn solve_a(input: &str) {
    let mut lines = input.lines();
    let first = lines.next().unwrap();
    let start_pos = first.find('S').unwrap();

    let _empty = lines.next();

    let mut state: Vec<u32> = vec![0; first.len()];
    let mut ways: Vec<u64> = vec![0; first.len()];
    state[start_pos] = 1;
    ways[start_pos] = 1;
    let mut count_a = 0;
    let mut count_b: u64 = 1;
    for row in lines.step_by(2) {
        // println!("{row}");
        let mut splitted = 0;
        let mut merged = 0;
        let mut delta = 0;

        for (i, c) in row.chars().enumerate() {
            match (c, state[i]) {
                ('^', 1) => {
                    print!("^ ");
                    // print!("{} ", ways[i]);
                    state[i] = 0;

                    // ways[i - 1] = ways[i];
                    // ways[i + 1] = ways[i];

                    let ps = (state[i - 1], state[i + 1]);

                    state[i - 1] = 1;
                    state[i + 1] = 1;

                    ways[i - 1] += ways[i];
                    ways[i + 1] += ways[i];
                    ways[i] = 0;

                    count_a += 1;
                    splitted += 2;
                    match ps {
                        (0, 0) => {}
                        (1, 0) => merged += 1,
                        (0, 1) => merged += 1,
                        (1, 1) => merged += 2,
                        _ => {}
                    }

                    // ways[]
                }
                ('^', 0) => {
                    print!("^ ");
                }
                (_, 0) => {
                    print!(". ")
                }
                (_, 1) => {
                    print!(". ")
                }
                _ => panic!(),
            }
        }
        println!();
        println!();

        let mut n = 0;
        for s in state.iter() {
            if *s > 0 {
                n += 1;
                print!("| ");
            } else {
                print!(". ");
            }
        }
        count_b = ways.iter().sum::<u64>();
        println!("{n}, splitted: {splitted}, merged: {merged}, ways: {count_b}",);
        println!()
    }
    println!("count a: {count_a}");
    println!("count b: {count_b}");
}

fn main() {
    let input = read_to_string("input/day7.txt").unwrap();
    solve_a(&input);
}
