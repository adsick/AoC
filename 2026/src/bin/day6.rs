use aoc2026::{decimal, input};
use nom::{
    Parser, bytes::complete::tag, character::complete::char, multi::separated_list0,
    sequence::separated_pair,
};

const MARK: usize = usize::MAX;

fn main() {
    pt1();
}

#[derive(Debug)]
struct Graph(Vec<Vec<usize>>);

impl Graph {
    pub fn new() -> Self {
        Graph(vec![])
    }

    pub fn connect(&mut self, i: usize, to: usize) {
        self.allocate(i);

        self.0[i - 1].push(to - 1);

        self.allocate(to);

        self.0[to - 1].push(i - 1);
    }

    fn allocate(&mut self, i: usize) {
        if self.0.len() <= i {
            self.0.resize(i, vec![MARK]);
        }
    }

    pub fn eat(&mut self, i: usize) {
        let prev = std::mem::take(&mut self.0[i]);

        for p in prev {
            if p == MARK {
                continue;
            }

            let Some(prev) = self.0.get_mut(p) else {
                continue;
            };

            let Some(ix) = prev.iter().position(|el| *el == i) else {
                continue;
            };
            prev.swap_remove(ix);
        }
    }
}

fn parse(input: &str, g: &mut Graph) {
    let (_, (from, to)) = separated_pair(decimal, tag("-"), separated_list0(char(','), decimal))
        .parse(input)
        .unwrap();

    to.iter().for_each(|to| g.connect(from, *to));
}

fn pt1() {
    let input = input!("");
    let mut g = Graph::new();
    for line in input {
        parse(&line, &mut g);
    }

    dbg!(&g);

    let len = g.0.len();
    dbg!(len);

    let mut buf = vec![];
    loop {
        g.0.iter()
            .enumerate()
            .filter(|el| el.1.len() > 0 && el.1.len() <= 3)
            .for_each(|el| buf.push(el.0));

        if buf.len() <= 1 {
            println!(
                "ans1: {}",
                g.0.iter().position(|el| el.len() > 0).unwrap() + 1
            );
            return;
        }

        for n in &buf {
            g.eat(*n)
        }
        println!("buf len: {}", buf.len());
        buf.clear();
    }
}
