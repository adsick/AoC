use std::collections::HashMap;

use aoc2026::input;

fn main() {
    let input = input!();
    let mut c = HashMap::<u32, u32>::new();
    for i in input {
        let n = i.parse().unwrap();
        *c.entry(n).or_default() += 1;
    }

    let (res1, res2) = c.iter().fold((vec![], vec![]), |(mut a1, mut a2), el| {
        let el = (*el.0, *el.1);

        a1.push(el);
        a2.push(el);
        a1.sort_unstable_by(|a, b| a.1.cmp(&b.1).reverse());
        a2.sort_unstable_by(|a, b| a.1.cmp(&b.1));
        a1.truncate(3);
        a2.truncate(3);
        (a1, a2)
    });

    let ans1 = res1.iter().map(|(e, _c)| *e).reduce(|a, b| a * b);
    let ans2 = res2.iter().map(|(e, _c)| *e).reduce(|a, b| a * b);
    dbg!(ans1, ans2);
}
