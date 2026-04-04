use std::{
    collections::HashSet,
    fmt::{Debug, Display},
    fs::read_to_string,
    hash::Hash,
    str::FromStr,
    thread::sleep,
    time::Duration,
};

type Amount = u32;
type ShapeId = usize;

type Shapes = Vec<HashSet<Shape>>;
type Regions = Vec<(usize, usize)>;
type Required = Vec<[Amount; 6]>;

// 0 1 2
// 3 4 5
// 6 7 8
//
// 6 3 0
// 7 4 1
// 8 5 2

#[derive(PartialEq, Eq, Clone, Copy)]
struct Shape([u8; 9]);

impl Shape {
    fn rotate(&self) -> Shape {
        let mut shape = [0; 9];

        for i in 0..3 {
            for j in 0..3 {
                shape[i * 3 + j] = self.0[(2 - i) + j * 3];
            }
        }

        Shape(shape)
    }
}

impl FromStr for Shape {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut shape = [0; 9];
        for (i, l) in s.lines().enumerate() {
            for (j, c) in l.chars().enumerate() {
                if c == '#' {
                    shape[i * 3 + j] = 1;
                }
            }
        }
        Ok(Shape(shape))
    }
}

impl Debug for Shape {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for i in 0..3 {
            for j in 0..3 {
                if self.0[i * 3 + j] == 1 {
                    write!(f, "#")?
                } else {
                    write!(f, ".")?
                }
            }
            writeln!(f)?;
        }
        Ok(())
    }
}

impl Hash for Shape {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

#[derive(Clone)]
struct Field {
    w: usize,
    h: usize,
    map: Vec<u8>,
    // shapes:
}

impl Field {
    fn new((w, h): (usize, usize)) -> Self {
        Field {
            w,
            h,
            map: vec![0; w * h],
        }
    }

    fn see_if_fits(&self, s: &Shape, (x, y): (usize, usize)) -> bool {
        for i in 0..3 {
            for j in 0..3 {
                if s.0[i * 3 + j] == 1 && self.map[(y + i) * self.w + j + x] != 0 {
                    return false;
                }
            }
        }
        true
    }

    fn put(&mut self, s: &Shape, id: usize, (x, y): (usize, usize)) {
        for i in 0..3 {
            for j in 0..3 {
                self.map[(y + i) * self.w + j + x] = s.0[i * 3 + j] * (id as u8 + 1)
            }
        }
    }

    fn print(&mut self) {
        for i in 0..self.h {
            for j in 0..self.w {
                let e = self.map[i * self.w + j];
                if e == 0 {
                    print!(".");
                } else {
                    print!("{e}");
                }
            }
            println!();
        }
    }
}

fn parse(input: &str) -> (Shapes, Regions, Required) {
    let sections = input.split("\n\n");
    let mut shapes: Shapes = vec![];
    let mut regions: Regions = vec![];
    let mut required: Required = vec![];

    let mut leftover = "";
    for s in sections {
        let Some((left, right)) = s.split_once(":\n") else {
            leftover = s;
            break;
        };
        // println!("parsing\n{right}");
        if left.parse::<usize>().is_ok() {
            let mut shape = right.parse::<Shape>().unwrap();
            let mut set = HashSet::new();
            set.insert(shape);
            for _ in 0..3 {
                shape = shape.rotate();
                // println!("{:?}", shape);
                set.insert(shape);
            }

            shapes.push(set);
        }
    }
    // println!("{shapes:#?}");

    for s in leftover.lines() {
        let (left, right) = s.split_once(": ").unwrap();
        let (x, y) = left.split_once('x').unwrap();
        let (x, y) = (x.parse().unwrap(), y.parse().unwrap());
        regions.push((x, y));
        let mut it = right.split(' ').map(|r| r.parse().unwrap());
        required.push(std::array::from_fn(|_i| it.next().unwrap()));
    }

    // println!("{regions:?}");
    // println!("{required:?}");
    (shapes, regions, required)
}

fn solve1(shapes: Shapes, regions: Regions, required: Required) {
    let mut can_fit = 0;
    let mut total = regions.len();

    for i in 0..regions.len() {
        let (w, h) = regions[i];

        let mut presents_area = 0;
        let box_area = w * h;

        for presents in required[i] {
            presents_area += presents as u64 * 7;
        }

        if presents_area > box_area as u64 {
            print!("wow: {presents_area} > {box_area}");
            total -= 1;
        } else {
            println!("maybe can fit")
        }

        continue;

        // let mut stack = Vec::new();

        for yo in 0..4 {
            for xo in 0..4 {
                let remaining = required[i];
                let mut remaining_c: u32 = remaining.iter().sum();

                sleep(Duration::from_millis(50));

                let mut field = Field::new((w, h));

                let res = 'o: loop {
                    for i in 0..6 {
                        // 6
                        sleep(Duration::from_millis(100));
                        let shape = shapes[i].iter().next().unwrap();

                        let mut some_fit = false;

                        'fy: for y in yo..=h - 3 {
                            for x in xo..=w - 3 {
                                if field.see_if_fits(shape, (x, y)) {
                                    field.put(shape, i, (x, y));
                                    some_fit = true;
                                    break 'fy;
                                }
                            }
                        }

                        if !some_fit {
                            println!("can't fit");
                            break 'o false;
                        }
                        field.print();
                        println!()
                    }
                };

                if res {
                    break;
                }
            }
        }
    }
    
    println!("ans {total}")
    
}

fn main() {
    let input = read_to_string("input/day12.txt").unwrap();
    let (shapes, regions, required) = parse(&input);

    solve1(shapes, regions, required);
}
