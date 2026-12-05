use std::collections::HashSet;

use aoc2026::input;
use nom::{
    IResult, Parser,
    branch::alt,
    bytes::tag,
    character::complete::{char, digit1, multispace0},
    combinator::value,
    multi::separated_list0,
    sequence::{delimited, preceded, separated_pair},
};

fn main() {
    pt1();
    pt2();
}

#[derive(Clone, Debug, PartialEq)]
enum Op {
    Push(u8),
    Mul(u8),
    Div(u8),
    Repl(u8, u8),
    Oct,
    Bksp,
}

impl Op {
    fn apply(&self, arg: u32) -> u32 {
        match self {
            Op::Push(n) => arg * 10 + *n as u32,
            Op::Mul(n) => arg * *n as u32,
            Op::Div(n) => arg / *n as u32,
            Op::Repl(a, b) => Self::replace(arg, *a, *b),
            Op::Oct => Self::oct(arg),
            Op::Bksp => arg / 10,
        }
    }

    // cringe, yes, but we're fighting with pythonists out there
    fn replace(n: u32, a: u8, b: u8) -> u32 {
        n.to_string()
            .replace(&a.to_string(), &b.to_string())
            .parse()
            .unwrap()
    }

    fn oct(n: u32) -> u32 {
        format!("{n:o}").parse().unwrap()
    }
}

fn from_dec(input: &str) -> Result<u8, std::num::ParseIntError> {
    input.parse::<u8>()
}

fn decimal(input: &str) -> IResult<&str, u8> {
    digit1.map_res(from_dec).parse(input)
}

fn parse_push(input: &str) -> IResult<&str, Op> {
    let res = decimal.map(Op::Push).parse(input);
    res
}

fn parse_mul(input: &str) -> IResult<&str, Op> {
    preceded(char('*'), decimal).map(Op::Mul).parse(input)
}

fn parse_div(input: &str) -> IResult<&str, Op> {
    preceded(char('/'), decimal).map(Op::Div).parse(input)
}

fn parse_repl(input: &str) -> IResult<&str, Op> {
    let res = separated_pair(decimal, tag("->"), decimal)
        .map(|(a, b)| Op::Repl(a, b))
        .parse(input);
    res
}

fn parse_cmd(input: &str) -> IResult<&str, Op> {
    alt((value(Op::Oct, tag("oct")), value(Op::Bksp, tag("bksp")))).parse(input)
}

fn parse_op(input: &str) -> IResult<&str, Op> {
    // order of parsers matters (as with other choices like 'match'). here 'parse_push' succeded first.
    // there still should be some way of proper "grouping", maybe it's recognize?
    // no, looks like it's 'all_consuming'. not quite elegant, since each individual parser should be wrapped in it
    // (otherwise the first option would still match and you will get nothing)
    // UPD: 'all_consuming' is still the wrong one since each parser get's the entire input even when you "scope" it
    // using "delimited" like here. that means `parse_push` doesn't consume entire input.
    // The actual solution would be to parse square brakets in each `parse_*op*` function.
    let op = alt((parse_mul, parse_div, parse_repl, parse_cmd, parse_push));
    let res = delimited(char('['), op, char(']')).parse(input);
    res
}

fn ops_list(input: &str) -> IResult<&str, Vec<Op>> {
    separated_list0(multispace0, parse_op).parse(input)
}

fn pt1() {
    let input = input!("").next().unwrap();

    let (_i, ops) = ops_list(&input).unwrap();

    let mut m = HashSet::new();
    rec1(0, ops.as_slice(), &mut m, 2);

    let res: u32 = m.iter().sum();
    dbg!(res);
}

fn pt2() {
    let input = input!("").next().unwrap();

    let ops = ops_list(&input).unwrap().1;

    let mut s = vec![0];
    let mut m = HashSet::new();
    while let Some(n) = s.pop() {
        rec2(n, ops.as_slice(), &mut s, &mut m);
    }
    let res = m.iter().sum::<u32>();
    dbg!(res);
}

fn rec1(n: u32, ops: &[Op], m: &mut HashSet<u32>, d: u32) {
    for op in ops {
        let next = op.apply(n);
        m.insert(next);
        if d != 0 {
            rec1(next, ops, m, d - 1);
        }
    }
}

fn rec2(n: u32, ops: &[Op], s: &mut Vec<Call>, m: &mut HashSet<u32>) {
    for op in ops {
        let next = op.apply(n);
        if next > 9999 {
            continue;
        }
        if m.insert(next) {
            s.push(next);
        }
    }
}

type Call = u32;

#[cfg(test)]
mod test {
    use crate::{Op, ops_list};

    #[test]
    fn test_parse_ops() {
        let (i, ops) = ops_list("[1->9] [*7] [oct] [0->9] [3] [bksp] [*9] [/2] [6]").unwrap();
        assert!(i.is_empty());
        assert_eq!(
            &ops[..],
            [
                Op::Repl(1, 9),
                Op::Mul(7),
                Op::Oct,
                Op::Repl(0, 9),
                Op::Push(3),
                Op::Bksp,
                Op::Mul(9),
                Op::Div(2),
                Op::Push(6)
            ]
        );
    }
}
