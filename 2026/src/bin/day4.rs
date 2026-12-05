use aoc2026::input;

fn main() {
    pt2();
}

// roygbv
fn pt1() {
    let input = input!("");

    let mut res = 0;

    for b in input {
        let c = convert(&b);
        let mut prog = vec![0];

        't: while !test1(&c, &prog) {
            let mut i = 0;
            while prog[i] == 5 {
                prog[i] = 0;
                i += 1;

                if i == prog.len() {
                    prog.push(0);
                    if prog.len() > c.len() {
                        panic!();
                    }
                    continue 't;
                }
            }
            prog[i] += 1;
            // dbg!(&prog);
        }
        res += prog.len();
    }
    dbg!(res);
}

// 1213 too low
fn pt2() {
    let input = input!("");

    let mut c = vec![];
    for b in input {
        c.append(&mut convert(&b))
    }

    dbg!(c.len());

    for q in 1..=c.len() {
        dbg!(q);
        let mut good = true;
        'o: for offset in 0..q {
            dbg!(offset);
            let mut prev = 0;
            for c in c.iter().skip(offset).step_by(q) {
                if *c == 0 {
                    continue;
                }

                if prev == 0 {
                    prev = *c;
                    // whoa: for some reason uncommenting this prevents result from printing!
                    // dbg!(prev);
                    continue;
                }
                if *c != prev {
                    println!("bad");
                    good = false;
                    break 'o;
                }
            }
        }
        if good {
            println!("good: {q}");
            dbg!(q);
            break;
        }
    }

    // dbg!(res);
}

fn convert(code: &str) -> Vec<u8> {
    let mut res = vec![];
    for c in code.chars() {
        res.push(match c {
            '?' => 0,
            'r' => 1,
            'o' => 2,
            'y' => 3,
            'g' => 4,
            'b' => 5,
            'v' => 6,
            _ => unreachable!(),
        })
    }
    res
}

fn test1(code: &[u8], prog: &[u8]) -> bool {
    code.iter()
        .zip(prog.iter().cycle().take(code.len()))
        .all(|(a, b)| {
            if *a == 0 {
                return true;
            }
            *a == b + 1
        })
}
