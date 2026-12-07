advent_of_code::solution!(5);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Ops {
    Append(u64),
    Mul(u64),
    Div(u64),
    Replace(u64, u64),
    Oct,
    Backspace
}

impl Ops {
    pub fn apply(&self, x: u64) -> u64 {
        match self {
            Ops::Append(n) => x * 10 + n,
            Ops::Mul(n) => x * n,
            Ops::Div(n) => x / n,
            Ops::Replace(a, b) => {
                let x_str = x.to_string();
                let replaced = x_str.replace(&a.to_string(), &b.to_string());
                replaced.parse::<u64>().unwrap()
            },
            Ops::Oct => {
                let x_str = format!("{:o}", x);
                x_str.parse::<u64>().unwrap()
            },
            Ops::Backspace => x / 10,
        }
    }

    pub fn apply_with_limit(&self, x: u64) -> u64 {
        let result = self.apply(x);
        if result > 9999 { x } else { result }
    }
}

use std::collections::HashSet;

use nom::{IResult, Parser};
use nom::character::complete::{u64, space1};
use nom::multi::separated_list1;
use nom::sequence::{delimited, preceded, separated_pair};
use nom::bytes::complete::tag;
use nom::branch::alt;

fn parse_input(input: &str) -> IResult<&str, Vec<Ops>> {
    separated_list1(space1, 
        delimited(
            tag("["),
            alt((
                separated_pair(u64, tag("->"), u64).map(|(a, b)| Ops::Replace(a, b)),
                u64.map(Ops::Append),
                preceded(tag("*"), u64).map(Ops::Mul),
                preceded(tag("/"), u64).map(Ops::Div),
                tag("oct").map(|_| Ops::Oct),
                tag("bksp").map(|_| Ops::Backspace)
            )),
            tag("]")
        )
    ).parse(input.trim())
}

pub fn part_one(input: &str) -> Option<u64> {
    let buttons = parse_input(input).unwrap().1;
    let mut results = HashSet::new();
    results.insert(0);

    for &button in &buttons {
        let mut cur = 0;
        cur = button.apply(cur);
        results.insert(cur);
        for &button2 in &buttons {
            let mut cur2 = cur;
            cur2 = button2.apply(cur2);
            results.insert(cur2);
            for &button3 in &buttons {
                let mut cur3 = cur2;
                cur3 = button3.apply(cur3);
                results.insert(cur3);
            }
        }
    }

    Some(results.iter().sum())
}

pub fn part_two(input: &str) -> Option<u64> {
    let buttons = parse_input(input).unwrap().1;
    let mut results = HashSet::new();
    results.insert(0);
    let mut todo = results.clone();

    while !todo.is_empty() {
        let next = *todo.iter().next().unwrap();
        todo.remove(&next);
        for &button in &buttons {
            let cur = button.apply_with_limit(next);
            if results.insert(cur) {
                todo.insert(cur);
            }
        }
    }

    Some(results.iter().sum())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(4268));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(35332647));
    }
}
