use aoc2026::input;

fn main() {
    pt2();
}

fn pt1() {
    let map = read_map("");
    let w = map[0].len();
    let h = map.len();
    let mut res = 0;
    for (i, row) in map[0..h - 1].iter().enumerate() {
        for (j, a) in row[0..w - 1].iter().enumerate() {
            if *a == 1 {
                for jj in j + 1..w {
                    if row[jj] == 1 {
                        let s = jj - j;
                        if check_tree(&map, i as i32 + s as i32, j as i32).unwrap_or_default()
                            && check_tree(&map, i as i32 + s as i32, jj as i32).unwrap_or_default()
                        {
                            res += 1;
                        }
                    }
                }
            }
        }
    }
    dbg!(res);
}

fn pt2() {
    let map = read_map("");
    let w = map[0].len();
    let h = map.len();
    let mut res = 0;

    // 1; 0 -> 0; 1
    // 0; 1 -> -1; 0
    for i in 0i32..(h - 1) as i32 {
        for j in 0i32..(w - 1) as i32 {
            if map[i as usize][j as usize] == 1 {
                for si in 0i32..=(h - 1) as i32 {
                    for sj in 1i32..=(w - 1) as i32 {
                        let Some(true) = check_tree(&map, i + si, j + sj) else {
                            continue;
                        };

                        let Some(true) = check_tree(&map, i + sj, j - si) else {
                            continue;
                        };

                        if let Some(true) = check_tree(&map, i + si + sj, j + sj - si) {
                            // println!("({i}, {j}), ({si}, {sj})");
                            res += 1;
                        }
                    }
                }
            }
        }
    }
    dbg!(res);
}

fn read_map(extra: &str) -> Vec<Vec<u32>> {
    let mut map = vec![];
    let input = input!(extra);

    for l in input {
        let mut row = vec![];
        for c in l.chars() {
            let n = match c {
                '.' => 0,
                '#' => 1,
                _ => unreachable!(),
            };
            row.push(n);
        }
        map.push(row);
    }
    map
}

fn check_tree(map: &[Vec<u32>], i: i32, j: i32) -> Option<bool> {
    let w = map[0].len();
    let h = map.len();

    if i < 0 || j < 0 {
        return None;
    }

    let i = i as usize;
    let j = j as usize;

    if i >= h || j >= w {
        return None;
    }

    Some(map[i][j] == 1)
}
