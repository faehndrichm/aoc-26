use std::{
    fs::{self, File},
    i64::{MAX, MIN},
    io::{BufRead, BufReader},
};

struct Instruction {
    operation: Operation,
    condition: Option<Condition>,
}

impl Instruction {
    fn new(operation: Operation, condition: Option<Condition>) -> Self {
        Instruction {
            operation: operation,
            condition: condition,
        }
    }
}

#[derive(Clone, Copy)]
enum Operation {
    Add(i64),
    Substract(i64),
}

enum Condition {
    Greater(i64),
    Lesser(i64),
}

fn main() {
    let text = fs::read_to_string("input.txt").unwrap();
    let instructions = parse(&text);

    let acc = solve(&instructions, 2026);
    println!("I: {acc}");

    let count = solve_reversed(&instructions, 2026);
    println!("II: {count}");
}

fn parse(text: &str) -> Vec<Instruction> {
    text.lines()
        .map(|line| {
            let mut cond = None;
            let mut line2 = line.strip_prefix("acc = ").unwrap();
            if line2.contains("if") {
                let (ll, if_part) = line2.split_once(" if ").unwrap();
                line2 = ll;
                let parts: Vec<&str> = if_part.split(" ").collect();
                let num = parts[2].parse().unwrap();

                if parts[1] == "<" {
                    cond = Some(Condition::Lesser(num));
                } else if parts[1] == ">" {
                    cond = Some(Condition::Greater(num));
                }
            }

            let parts: Vec<&str> = line2.split(" ").collect();

            let operation = if parts[1] == "+" {
                Operation::Add(parts[2].parse().unwrap())
            } else if parts[1] == "-" {
                Operation::Substract(parts[0].parse().unwrap())
            } else {
                panic!("unexpected operator: {}", parts[1]);
            };

            Instruction::new(operation, cond)
        })
        .collect()
}

fn solve(instructions: &[Instruction], mut acc: i64) -> i64 {
    for instruction in instructions {
        let applies = match instruction.condition {
            Some(Condition::Lesser(num)) => acc < num,
            Some(Condition::Greater(num)) => acc > num,
            None => true,
        };

        if !applies {
            continue;
        }

        match instruction.operation {
            Operation::Add(num) => acc += num,
            Operation::Substract(num) => acc = num - acc,
        }
    }
    acc
}

type Range = (i64, i64);
fn reverse_oepration(operation: Operation, range: Range) -> Range {
    match operation {
        Operation::Add(n) => (range.0 - n, range.1 - n),
        Operation::Substract(n) => (n - range.1, n - range.0),
    }
}

fn solve_reversed(instructions: &[Instruction], acc: i64) -> usize {
    let mut ranges = Vec::new();
    let mut last_ranges = Vec::new();

    last_ranges.push((acc, acc));

    for (i, instruction) in instructions.iter().rev().enumerate() {
        println!("{i}");
        ranges.clear();

        for &(lo, hi) in &last_ranges {
            let (new_lo, new_hi) = reverse_oepration(instruction.operation, (lo, hi));
            match instruction.condition {
                Some(Condition::Lesser(num)) => {
                    // can we get the number when we apply the statement
                    ranges.push((new_lo, new_hi.min(num - 1)));
                    // can we get the number when we skip
                    ranges.push((lo.max(num), hi));
                }
                Some(Condition::Greater(num)) => {
                    // can we get the number when we apply the statement
                    ranges.push((new_lo.max(num + 1), new_hi));
                    // can we get the number when we skip
                    ranges.push((lo, hi.min(num)));
                }
                None => {
                    ranges.push((new_lo, new_hi));
                }
            };
        }

        ranges.retain(|&(lo, hi)| lo <= hi); // remove empty ranges
        ranges.sort_unstable();

        last_ranges.clear();
        for &(lo, hi) in &ranges {
            match last_ranges.last_mut() {
                Some(last) if lo <= last.1 + 1 => last.1 = last.1.max(hi),
                _ => last_ranges.push((lo, hi)),
            }
        }
    }

    last_ranges
        .iter()
        .map(|&(lo, hi)| (hi - lo + 1) as usize)
        .sum()
}
