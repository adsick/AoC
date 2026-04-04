use std::fs::File;
use std::io::{BufRead, BufReader};

pub fn main() {
    let input = BufReader::new(File::open("input/day1.txt").unwrap());

    let lines = input.lines();

    let mut pos = 50;
    let mut ca = 0;
    let mut cb = 0;
    for l in lines {
        let l = l.unwrap();

        let (dir, len) = l.split_at(1);

        let mut len: i32 = len.parse().unwrap();

        if dir == "L" {
            len *= -1;
        }

        // pos += len;

        let old_pos = pos;
        pos += len % 100;

        let cb_old = cb;

        if old_pos != 0 && pos < 0 {
            cb += 1;
        }
        
        if pos > 100 {
            cb += 1;
        }

        let n = (len / 100).abs();
        cb += n;

        pos %= 100;
        if pos < 0 {
            pos += 100;
        }

        if pos == 0 {
            ca += 1;
            cb += 1;
        }

        if cb > cb_old {
            
            println!("{l}: +{}", cb - cb_old);
            println!("pos: {pos}\n");
        }
    }
    println!("a: {ca}");
    println!("b: {cb}");
}
