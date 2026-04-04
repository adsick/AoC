use std::{
    collections::{HashMap, HashSet, VecDeque},
    fs::read_to_string,
};

type Graph<'a> = HashMap<&'a str, Vec<&'a str>>;

fn solve(input: &str) {
    let mut g = Graph::new();
    let mut inv = Graph::new();

    let mut c = 0;
    for l in input.lines() {
        let (from, to) = l.split_once(": ").unwrap();

        let to: Vec<&str> = to.split(' ').collect();
        g.insert(from, to.clone());
        for t in to {
            let entry = inv.entry(t).or_default();
            entry.push(from);
            c += 1;
            // println!("{}", entry.len());
        }
    }

    println!("count: {c}");
    // let ans = traverse(&g, "svr", false, false, vec![]);
    let mut coverage = HashSet::new();
    let mut dac_reachability = HashSet::new();
    let mut fft_reachability = HashSet::new();
    let mut out_reachability = HashSet::new();
    // let mut svr_reachability = HashSet::new();

    let svr_depth = reachability2(&g, "svr", &mut coverage);
    let dac_depth = reachability2(&inv, "dac", &mut dac_reachability);
    let fft_depth = reachability2(&inv, "fft", &mut fft_reachability);
    let out_depth = reachability2(&inv, "out", &mut out_reachability);

    dbg!((svr_depth, dac_depth, fft_depth, out_depth));

    let dac_coverage: HashSet<&str> = coverage
        .intersection(&dac_reachability)
        .map(|s| *s)
        .collect();

    println!(
        "dac reachability ({}): {dac_reachability:?}",
        dac_reachability.len(),
    );
    println!("dac coverage ({}): {dac_coverage:?}", dac_coverage.len(),);

    // println!(
    //     "svr ({}): {coverage:?}\n\ndac ({}): {dac_reachability:?}\n\nfft ({}): {fft_reachability:?}\n\nout ({}): {out_reachability:?}\n", // {}: {svr_reachability:?}
    //     coverage.len(),
    //     dac_reachability.len(),
    //     fft_reachability.len(),
    //     out_reachability.len(),
    // );

    // ffs is reachable from dac,
    // dac is not reachable from fft

    // out is reachable from both

    // svr -> dac -> fft -> out

    // let mut cache = HashMap::new();
    let (svr_fft, md) = traverse(&g, "svr", "fft", 0, &fft_reachability, &mut HashMap::new());
    let (fft_dac, md) = traverse(&g, "fft", "dac", 0, &dac_reachability, &mut HashMap::new());
    let (dac_out, md) = traverse(&g, "dac", "out", 0, &out_reachability, &mut HashMap::new());

    dbg!((svr_fft, fft_dac, dac_out));

    // println!(
    //     "diff with dac: {:?}",
    //     out_reachability
    //         .difference(&dac_reachability)
    //         .collect::<Vec<_>>()
    // );

    // println!(
    //     "diff with fft: {:?}",
    //     out_reachability
    //         .difference(&fft_reachability)
    //         .collect::<Vec<_>>()
    // );

    // return;
    // let (ans, max_depth) = traverse(
    //     &mut g, "svr", "fft",
    //     0, // &dac_reachability,
    //       // &fft_reachability,
    //       // &out_reachability,
    // );

    let ans = svr_fft * fft_dac * dac_out;

    println!("ans: {ans}")
}

fn reachability2<'a>(inv: &'a Graph, location: &'a str, reachable: &mut HashSet<&'a str>) -> u32 {
    let mut stack = vec![(location, 0)];
    let mut max_depth = 0;

    while let Some((location, depth)) = stack.pop() {
        // println!("{}", stack.len());
        max_depth = max_depth.max(depth);
        if reachable.insert(location) {
            if let Some(node) = inv.get(location) {
                for n in node {
                    stack.push((n, depth + 1))
                }
            }
        }
    }
    max_depth
}

fn traverse<'a>(
    g: &'a Graph,
    location: &'a str,
    target: &str,
    depth: u32,
    // mut dac: bool,
    // mut fft: bool,
    reachability: &HashSet<&str>,
    cache: &mut HashMap<&'a str, u64>, // fft_reachability: &HashSet<&str>,                     // out_reachability: &HashSet<&str>,
) -> (u64, u32) {
    let mut sum = 0;
    // println!("{depth}");
    // println!("{location}");
    // if !dac && location == "dac" {
    //     dac = true;
    // }

    // if !fft && location == "fft" {
    //     fft = true;
    // }

    if let Some(c) = cache.get(location) {
        return (*c, depth);
    }

    if location == target {
        // print!(".");
        return (1, depth);
    }

    // if !out_reachability.contains(location) {
    //     print!("shortcut (out)");
    //     return 0;
    // }

    // if !dac && !dac_reachability.contains(location) {
    //     // print!("shortcut (dac)");
    //     g.remove(location);
    //     println!("g len: {}", g.len());
    //     return 0;
    // }

    // if !fft && !fft_reachability.contains(location) {
    //     g.remove(location);
    //     println!("g len: {}", g.len());
    //     // print!("shortcut (fft)");
    //     return 0;
    // }

    let mut max_depth = depth;

    if let Some(node) = g.get(location).cloned() {
        // println!("{depth}, {}", node.len());
        for next in node {
            if !reachability.contains(next) {
                continue;
            }

            let (added_sum, new_depth) = traverse(
                g,
                next,
                target,
                depth + 1,
                // dac,
                // fft,
                reachability,
                cache,
                // &dac_reachability,
                // &fft_reachability,
                // &out_reachability,
            );

            sum += added_sum;
            max_depth = max_depth.max(new_depth);
        }
    }

    // println!("sum: {sum}");

    cache.insert(location, sum);

    (sum, max_depth)
}

fn main() {
    let input = read_to_string("input/day11.txt").unwrap();
    solve(&input);
}
