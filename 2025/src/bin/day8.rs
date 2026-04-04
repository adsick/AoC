use std::{
    collections::{HashMap, HashSet},
    f32,
    fs::read_to_string,
    time::Instant,
};

type N = i64;

// squared
fn dist(a: (N, N, N), b: (N, N, N)) -> N {
    (a.0 - b.0) * (a.0 - b.0) + (a.1 - b.1) * (a.1 - b.1) + (a.2 - b.2) * (a.2 - b.2)
}

struct Circuits(Vec<HashSet<usize>>);

impl Circuits {
    pub fn new() -> Self {
        Circuits(Vec::default())
    }

    pub fn connected(&self, i: usize, j: usize) -> bool {
        self.0.iter().any(|s| s.contains(&i) && s.contains(&j))
    }

    pub fn join(&mut self, i: usize, j: usize) {
        let jpos = self.0.iter().position(|s| s.contains(&j));

        let jset = if let Some(jp) = jpos {
            self.0.swap_remove(jp)
        } else {
            if let Some(iset) = self.0.iter_mut().find(|s| s.contains(&i)) {
                iset.insert(j);
            } else {
                let mut new_circuit = HashSet::new();
                new_circuit.insert(i);
                new_circuit.insert(j);
                self.0.push(new_circuit)
            }
            return;
        };

        if let Some(iset) = self.0.iter_mut().find(|s| s.contains(&i)) {
            iset.extend(jset);
        } else {
            let mut new_circuit = HashSet::new();
            new_circuit.insert(i);
            new_circuit.extend(jset);
            self.0.push(new_circuit)
        }
    }

    pub fn sort(&mut self) {
        self.0.sort_unstable_by_key(|s| s.len());
    }

    pub fn print(&self) {
        for c in self.0.iter() {
            println!("{c:?}");
        }
    }

    pub fn total(&self) -> usize {
        self.0.iter().map(|s| s.len()).sum()
    }
}

fn solve(input: &str) {
    let lines = input.lines();
    let mut point: Vec<(N, N, N)> = vec![];
    let mut circuits = Circuits::new();
    for l in lines {
        let mut it = l.split(',');
        let p = (
            it.next().unwrap().parse().unwrap(),
            it.next().unwrap().parse().unwrap(),
            it.next().unwrap().parse().unwrap(),
        );

        point.push(p);
        // tag.push(0u32);
    }

    let len = point.len();
    let mut distances = vec![vec![0; len]; len];
    let mut connectivity = vec![vec![0; len]; len];

    for i in 0..len {
        for j in 0..len {
            distances[i][j] = dist(point[i], point[j]);
        }
    }

    let mut count = 0;
    let inst = Instant::now();

    loop {
        println!(
            "{count}, {}, {}, {:.1?}",
            circuits.0.len(),
            circuits.total(),
            inst.elapsed()
        );
        let mut min = N::MAX;
        let mut min_pair = (0, 0);
        let mut found = false;
        for i in 0..len {
            for j in 0..len {
                if i == j {
                    continue;
                }

                if connectivity[i][j] == 1 {
                    continue;
                }

                let d = distances[i][j];
                if d >= min {
                    continue;
                }

                assert_ne!(d, 0);

                min = d;
                min_pair = (i, j);
                found = true;
            }
        }

        if !found {
            break;
        }

        count += 1;
        circuits.join(min_pair.0, min_pair.1);
        connectivity[min_pair.0][min_pair.1] = 1;
        connectivity[min_pair.1][min_pair.0] = 1;

        // TOO LOW: 972437700

        println!(
            "connected: {min_pair:?}, [{:?}, {:?}] dist: {min}",
            point[min_pair.0], point[min_pair.1]
        );

        if circuits.total() == 1000 {
            println!("ans: {}", point[min_pair.0].0 * point[min_pair.1].0);
            break;
        }
    }

    circuits.sort();
    circuits.print();
    // println!("circuits: {circuits:?}");

    // let largest = &circuits.0[circuits.0.len() - 3..];
    // let res = largest.iter().map(|s| s.len()).product::<usize>();

    // if res <= 87084 {
    //     println!("TOO LOW");
    // }
    // println!("res: {res:?}");
}

fn main() {
    let input = read_to_string("input/day8.txt").unwrap();
    solve(&input);
}
