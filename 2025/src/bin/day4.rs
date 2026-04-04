use std::fs::read_to_string;

const OFFSETS: [(isize, isize); 8] = [
    (-1, -1),
    (-1, 0),
    (-1, 1),
    (0, -1),
    (0, 1),
    (1, -1),
    (1, 0),
    (1, 1),
];

fn roll_or_zero(map: &[Vec<char>], i: isize, j: isize) -> u32 {
    if i < 0 || j < 0 {
        return 0;
    }

    let Some(row) = map.get(i as usize) else {
        return 0;
    };

    let Some(roll) = row.get(j as usize) else {
        return 0;
    };

    match roll {
        '.' => 0,
        '@' | 'x' => 1,
        _ => 0,
    }
}

fn solve_b(input: &str) {
    let len = input.split_once('\n').unwrap().0.len();
    let mut map = vec![vec!['.'; len]; len];

    for (i, row) in input.lines().enumerate() {
        for (j, roll) in row.chars().enumerate() {
            map[i][j] = roll;
        }
    }

    let mut total_removed = 0;
    loop {
        for i in 0..len {
            for j in 0..len {
                if map[i][j] == '.' {
                    continue;
                }

                let mut s = 0;

                for o in OFFSETS {
                    let ni = i as isize + o.0;
                    let nj = j as isize + o.1;
                    if roll_or_zero(&map, ni, nj) > 0 {
                        s += 1;
                    }
                }

                if s < 4 {
                    map[i][j] = 'x';
                    // total += 1;
                }
            }
        }

        let mut removed = 0;
        for row in &mut map {
            for roll in row {
                if *roll == 'x' {
                    *roll = '.';
                    removed += 1;
                }
            }
        }

        total_removed += removed;

        if removed == 0 {
            break;
        }
    }
    for row in map {
        for roll in row {
            print!("{roll}")
        }
        println!()
    }
    
    println!("answer b: {total_removed}");
}

fn solve_a(input: &str) {
    let len = input.split_once('\n').unwrap().0.len();
    let mut map = vec![vec!['.'; len]; len];
    let mut total = 0;

    for (i, row) in input.lines().enumerate() {
        for (j, roll) in row.chars().enumerate() {
            map[i][j] = roll;
        }
    }

    for i in 0..len {
        for j in 0..len {
            if map[i][j] == '.' {
                continue;
            }

            let mut s = 0;

            for o in OFFSETS {
                let ni = i as isize + o.0;
                let nj = j as isize + o.1;
                if roll_or_zero(&map, ni, nj) > 0 {
                    s += 1;
                }
            }

            if s < 4 {
                map[i][j] = 'x';
                total += 1;
            }
        }
    }

    for row in map {
        for roll in row {
            print!("{roll}")
        }
        println!()
    }
    println!("answer a: {total}");
}

fn main() {
    let input = read_to_string("input/day4.txt").unwrap();
    solve_b(&input);
}
