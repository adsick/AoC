use std::collections::HashSet;
use std::f32;
use std::fmt::Debug;
use std::thread::sleep;
use std::time::Duration;
use std::{fs::read_to_string, str::FromStr};

use itertools::Itertools;

// type Light = u64;
// type Button = u64;
type Button = Vec<usize>;
type Joltage = Vec<u32>;
type Presses = u32;

fn parse_button1(b: &str) -> Option<u64> {
    let b = b.strip_prefix('(')?;
    let b = b.strip_suffix(')')?;

    Some(
        b.split(',')
            .filter_map(|s| s.parse::<usize>().ok())
            .map(|n| (1 << n) as u64)
            .sum::<u64>(),
    )
}

fn parse_button2(b: &str) -> Option<Vec<usize>> {
    let b = b.strip_prefix('(')?;
    let b = b.strip_suffix(')')?;

    Some(
        b.split(',')
            .filter_map(|s| s.parse::<usize>().ok())
            .collect(),
    )
}

fn lights(mut l: u64) -> String {
    let mut res = String::new();
    while l > 0 {
        if l % 2 == 1 {
            res.push('#')
        } else {
            res.push('.')
        }
        l /= 2;
    }
    res
}

struct Machine {
    target: u64,
    lights: u64,
    buttons: Vec<Button>,
    joltage: Joltage,
}

impl FromStr for Machine {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let r = s.strip_prefix('[').ok_or(())?;

        let (target, r) = r.split_once("] ").ok_or(())?;

        let target: u64 = target
            .chars()
            .enumerate()
            .map(|(i, c)| (c == '#') as u64 * 1 << i)
            .sum();

        let (buttons, r) = r.split_once('{').ok_or(())?;
        let buttons = buttons.split(' ').filter_map(parse_button2).collect();

        let (joltage, _) = r.split_once('}').ok_or(())?;
        let joltage = joltage.split(',').filter_map(|j| j.parse().ok()).collect();

        Ok(Machine {
            target,
            lights: 0,
            buttons,
            joltage,
        })
    }
}

impl Debug for Machine {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Machine")
            .field("target", &lights(self.target))
            .field("lights", &lights(self.lights))
            // .field(
            //     "buttons",
            //     &self.buttons.iter().map(|b| lights(*b)).collect::<Vec<_>>(),
            // )
            .field("buttons", &self.buttons)
            .finish()
    }
}

fn len_sq(a: &[u32]) -> f32 {
    a.iter().map(|a| a * a).sum::<u32>() as f32
}

fn len(a: &[u32]) -> f32 {
    len_sq(a).sqrt()
}

fn dot(a: &[u32], b: &[u32]) -> f32 {
    a.iter().zip(b.iter()).map(|(a, b)| a * b).sum::<u32>() as f32
}

// assumes that b is same or smaller than a
fn sub(a: &[u32], b: &[u32]) -> Option<[u32; 10]> {
    let mut res = [0; 10];
    for i in 0..a.len() {
        res[i] = a[i].checked_sub(b[i])?;
    }
    Some(res)
}

fn solve2(input: &str) {
    let mut total = 0;
    let mut answers = 0;

    let mut k1: u64 = 0;
    let mut k2: u64 = 0;
    let mut k3: u64 = 0;

    'm: for (machine_no, l) in input.lines().enumerate() {
        total += 1;
        let machine = Machine::from_str(l).unwrap();
        println!("\n{machine_no} solving {:?}", &machine);
        let Machine {
            target: _,
            lights: _,
            buttons,
            joltage: target,
        } = machine;

        let mut bvecs: Vec<[u32; 10]> = vec![];
        let mut blens = vec![];

        for button in buttons.iter() {
            let mut v = [0; 10];
            for i in button {
                v[*i] += 1u32;
            }
            blens.push(len(&v));
            bvecs.push(v);
        }

        let mut j = vec![0; target.len()];
        // let mut stack: Vec<(Joltage, Presses)> = vec![];
        let mut stack: Vec<(Joltage, Presses)> = vec![(j, 0)];
        let mut visited = HashSet::<Joltage>::new();

        // let mut stack: Vec<usize> = vec![];
        // let mut pressed = vec![0; buttons.len()];
        let mut presses = 0;

        let mut min_dist = f32::INFINITY;
        let mut max_stack = 0;
        let mut candidates = 0;

        // 'o: loop {
        'o: while let Some((current_j, presses)) = stack.pop() {
            if visited.contains(&current_j) {
                continue;
            }

            visited.insert(current_j.clone());

            // println!("{}", stack.len());
            if stack.len() > max_stack {
                max_stack = stack.len();
            }

            if current_j == target {
                answers += 1;
                println!("\n\tladies and gentlemen... {answers}");
                println!("\tans: {presses}");
                continue 'm;
            }

            let d = sub(&target, &current_j).unwrap();
            let dlen = len(&d);

            if dlen < min_dist {
                min_dist = dlen;
            }

            let mut candidates = vec![];
            'b: for (i, button) in bvecs.iter().enumerate() {
                let mut j = current_j.clone();
                for (b, j) in button.iter().zip(j.iter_mut()) {
                    *j += *b;
                }

                let mut new_dlen = 0;
                for (j, tj) in j.iter().zip(target.iter()) {
                    if j > tj {
                        continue 'b;
                    }
                    new_dlen += (*j - tj) * (*j - tj);
                }
                candidates.push((j, new_dlen));
            }

            if candidates.is_empty() {
                continue;
            }
            
            candidates.sort_unstable_by(|(_i, lena), (_j, lenb)| lena.partial_cmp(lenb).unwrap());

            let k = if dlen > 100.0 {
                k1 += 1;
                1
            } else if dlen > 50.0 {
                k2 += 1;
                3
            } else {
                k3 += 1;
                5
            };

            let k = k.min(candidates.len() - 1);

            for (j, _dlen) in candidates.drain(..k) {
                stack.push((j, presses + 1));
            }

            // print!("{dlen:.1} ");

            // let mut dots: Vec<(usize, f32)> = bvecs
            //     .iter()
            //     .zip(blens.iter())
            //     .enumerate()
            //     .map(|(i, (bv, bl))| (i, dot(bv, &d) / *bl)) //  / *bl
            //     .collect();

            // let k_largest = dots
            //     .iter()
            //     .k_largest_by(k, |(_i, dota), (_j, dotb)| dota.partial_cmp(dotb).unwrap());

            // 'd: for (max_i, _dot) in k_largest {
            //     // 'd: for (max_i, _dot) in &dots[dots.len() - k..] {
            //     let button = bvecs[*max_i];

            //     let mut j = current_j.clone();

            //     for i in 0..target.len() {
            //         j[i] += button[i];
            //         if j[i] > target[i] {
            //             // println!("overflow");
            //             continue 'd;
            //         }
            //     }
            //     candidates += 1;
            //     stack.push((j, presses + 1))
            // }
        }
        println!(
            "\tsadness breaks my heard. min dist: {min_dist}, max_stack: {max_stack}, candidates: {candidates}"
        );
    }

    println!();
    println!("k1: {k1}, k2: {k2}, k3: {k3}");

    println!("total: {answers} (of {total})")
}

fn main() {
    let input = read_to_string("input/day10.txt").unwrap();
    solve2(&input);
}

// fn solve1(input: &str) {
//     let mut total = 0;
//     for l in input.lines() {
//         let machine = Machine::from_str(l).unwrap();
//         println!(" solving {:?}", &machine);
//         let Machine {
//             target,
//             lights: _,
//             buttons,
//             joltage: _,
//         } = machine;
//         let target = target;

//         let mut visited = HashSet::<u64>::new();
//         let mut stack = vec![0];

//         let mut d = 0;
//         'o: loop {
//             let mut new_stack = vec![];
//             for slights in stack.iter() {
//                 for b in buttons.iter() {
//                     let r = slights ^ b;
//                     if r == target {
//                         total += d + 1;
//                         break 'o;
//                     } else if !visited.contains(&r) {
//                         visited.insert(r);
//                         new_stack.push(r);
//                     }
//                 }
//             }

//             stack = std::mem::take(&mut new_stack);
//             d += 1;
//         }
//     }

//     println!("total: {total}")
// }
