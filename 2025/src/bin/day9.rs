use std::fs::read_to_string;

type N = i64;
type P = (N, N);

// point in box
fn pib(a: &P, b: &P, p: &P) -> bool {
    let (a, b) = ((a.0.min(b.0), a.1.min(b.1)), (a.0.max(b.0), a.1.max(b.1)));

    !((p.0 < a.0 || p.0 > b.0) || (p.1 < a.1 || p.1 > b.1))
}

fn intersect(a: &P, b: &P, c: &P, d: &P) -> bool {
    let (a, b) = ((a.0.min(b.0), a.1.min(b.1)), (a.0.max(b.0), a.1.max(b.1)));
    let (c, d) = ((c.0.min(d.0), c.1.min(d.1)), (c.0.max(d.0), c.1.max(d.1)));

    !(c.1 <= a.1 && d.1 <= a.1 || c.1 >= b.1 && d.1 >= b.1)
        && !(c.0 <= a.0 && d.0 <= a.0 || c.0 >= b.0 && d.0 >= b.0)
}

fn solve(input: &str) {
    let mut p: Vec<(N, N)> = vec![];
    for l in input.lines() {
        p.push(
            l.split_once(',')
                .map(|(a, b)| (a.parse().unwrap(), b.parse().unwrap()))
                .unwrap(),
        );
    }

    let mut max_area = 0;
    let mut max = (0, 0);

    let mut grid = vec![vec![None::<usize>; 1000]; 1000];
    let scale = 100_000 / 1000 as usize;

    let first_pos = (
        p[p.len() - 1].0 as usize / scale,
        p[p.len() - 1].1 as usize / scale,
    );
    let mut prev_pos = first_pos;

    for (i, point) in p.iter().enumerate() {
        let pos = (point.0 as usize / scale, point.1 as usize / scale);
        // for cells between point and prev

        for x_pos in pos.1.min(prev_pos.1)..=pos.1.max(prev_pos.1) {
            grid[x_pos][pos.0] = Some(i)
        }

        for y_pos in pos.0.min(prev_pos.0)..=pos.0.max(prev_pos.0) {
            grid[pos.1][y_pos] = Some(i)
        }

        prev_pos = pos;
    }

    // part 1

    // for i in 0..len {
    //     for j in i..len {
    //         if i == j {
    //             continue;
    //         }
    //         let a = (p[i].0.abs_diff(p[j].0) + 1) * (p[i].1.abs_diff(p[j].1) + 1);
    //         if a > max_area {
    //             max_area = a;
    //             max = (i, j);
    //         }
    //     }
    // }

    // part 2

    for i in 0..p.len() {
        // start
        let a = p[i];
        'o: for j in i..p.len() {
            if j == i {
                continue;
            }
            let b = p[j];

            for i in 0..p.len() {
                let c = p[i];
                let d = p[(i + 1) % p.len()];

                if intersect(&a, &b, &c, &d) {
                    // print!("%");
                    continue 'o;
                }
            }

            let a = (a.0.abs_diff(b.0) + 1) * (a.1.abs_diff(b.1) + 1);
            if a >= max_area {
                max_area = a;
                max = (i, j);
            }
        }
    }

    if max_area >= 1644094530 {
        println!("TOO HIGH");
    }
    println!("{p:?}");
    println!(
        "max_area: {max_area}, {:?} to {:?} | ix: {max:?}",
        p[max.0], p[max.1]
    );

    for (y_pos, row) in grid.iter().enumerate() {
        for (x_pos, id) in row.iter().enumerate() {
            let a = p[max.0];
            let b = p[max.1];
            let point = (x_pos as i64 * scale as i64, y_pos as i64 * scale as i64);

            if pib(&a, &b, &point) {
                print!("  O");
            } else if let Some(i) = id {
                print!("  #");
            } else {
                if y_pos == 0 {
                    print!("{x_pos:>3}")
                } else if x_pos == 0 {
                    print!("{y_pos:>3}")
                } else {
                    print!("  .")
                }
            }
        }
        println!();
    }
}

fn main() {
    let input = read_to_string("input/day9.txt").unwrap();
    solve(&input);
}
