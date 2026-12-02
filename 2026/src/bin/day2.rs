use aoc2026::input;

const R: u32 = 0;
const O: u32 = 1;
const Y: u32 = 2;
const G: u32 = 3;
const B: u32 = 4;
const V: u32 = 5;

fn main() {
    pt1();
    pt2();
}

fn pt1() {
    let input = input!("").next().unwrap();

    let mut last = 0;
    let mut res1 = 0;
    for waypoint in input.chars() {
        let n = to_n(waypoint);

        let d;
        if last < n {
            d = n - last;
        } else {
            d = (6 - last) + n;
        }
        res1 += d;
        last = n;
    }
    dbg!(res1);
}

fn pt2() {
    let input = input!("").next().unwrap();

    let mut c = [0u32; 6];
    for w in input.chars() {
        c[to_n(w) as usize] += 1;
    }

    let mut last = 0;
    let mut res = 0;
    loop {
        let mut max_d = 0;
        let mut max_i = None;

        for (i, n) in c.iter().enumerate() {
            if *n == 0 {
                continue;
            }
            let d = if last < i { i - last } else { (6 - last) + i };
            if d > max_d {
                max_d = d;
                max_i = Some(i);
            }
        }

        if let Some(i) = max_i {
            last = i;
            res += max_d;
            c[i] -= 1u32;
        } else {
            break;
        }
    }

    dbg!(res);
}

fn to_n(waypoint: char) -> u32 {
    match waypoint {
        'r' => R,
        'o' => O,
        'y' => Y,
        'g' => G,
        'b' => B,
        'v' => V,
        _ => unreachable!(),
    }
}
