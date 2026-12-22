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

fn reverse_oepration(operation: Operation, acc: i64) -> i64 {
    match operation {
        Operation::Add(num) => acc - num,
        Operation::Substract(num) => num - acc,
    }
}

fn solve_reversed(instructions: &[Instruction], acc: i64) -> usize {
    let mut numbers = Vec::new();
    let mut last_numbers = Vec::new();

    numbers.push(acc);

    for (i, instruction) in instructions.iter().rev().enumerate() {
        println!("{i}");
        std::mem::swap(&mut last_numbers, &mut numbers);
        numbers.clear();

        for &acc in &last_numbers {
            match instruction.condition {
                Some(Condition::Lesser(num)) => {
                    let new_acc = reverse_oepration(instruction.operation, acc);

                    // can we get the number when we apply the statement
                    if new_acc < num {
                        numbers.push(new_acc);
                    }

                    // can we get the number when we skip
                    if acc >= num {
                        numbers.push(acc);
                    }
                }
                Some(Condition::Greater(num)) => {
                    let new_acc = reverse_oepration(instruction.operation, acc);

                    // can we get the number when we apply the statement
                    if new_acc > num {
                        numbers.push(new_acc);
                    }

                    // can we get the number when we skip
                    if acc <= num {
                        numbers.push(acc);
                    }
                }
                None => {
                    let new_acc = reverse_oepration(instruction.operation, acc);
                    numbers.push(new_acc);
                }
            };
        }
    }
    numbers.sort_unstable();
    println!("{numbers:?}");
    numbers.len()
}
