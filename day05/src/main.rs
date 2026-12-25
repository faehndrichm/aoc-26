use std::{
    collections::{HashSet, VecDeque},
    fs,
};

#[derive(Clone, Copy)]
enum Button<'a> {
    Append(u8),
    Multiply(u8),
    Divide(u8),
    Replace(&'a str, &'a str),
    Oct,
    Backspace,
}

fn main() {
    let text = fs::read_to_string("input.txt").unwrap();
    let clean_text = text
        .trim()
        .strip_prefix("[")
        .unwrap()
        .strip_suffix("]")
        .unwrap();
    let buttons: Vec<_> = clean_text
        .split("] [")
        .map(|s| {
            if s == "oct" {
                Button::Oct
            } else if s == "bksp" {
                Button::Backspace
            } else if let Some(n) = s.strip_prefix('*') {
                Button::Multiply(n.parse().unwrap())
            } else if let Some(n) = s.strip_prefix('/') {
                Button::Divide(n.parse().unwrap())
            } else if let Some((a, b)) = s.split_once("->") {
                Button::Replace(a, b)
            } else {
                Button::Append(s.parse().unwrap())
            }
        })
        .collect();

    let mut unique_values = HashSet::new();

    for a in &buttons {
        for b in &buttons {
            for c in &buttons {
                let score = score_all(&vec![*a, *b, *c]);
                unique_values.insert(score);
            }
        }
    }

    let sum: u32 = unique_values.iter().sum();
    println!("I: {sum}");

    let mut queue: VecDeque<(u32, Vec<Button>)> = VecDeque::new();
    let mut values = HashSet::new();

    queue.push_back((0, vec![]));

    while let Some((score, combination)) = queue.pop_front() {
        for b in &buttons {
            let new_score = score_limit(score, b);
            if values.insert(new_score) {
                let mut new_combination = combination.clone();
                new_combination.push(*b);
                queue.push_back((new_score, new_combination));
            }
        }
    }

    let sum: u32 = values.iter().sum();
    println!("II: {sum}");
}

fn score_all(buttons: &Vec<Button>) -> u32 {
    let mut score: u32 = 0;
    for button in buttons {
        score = score_button(score, button);
    }
    score
}

fn score_limit(score: u32, button: &Button) -> u32 {
    let score = score_button(score, button);
    if score > 9999 { 0 } else { score }
}

fn score_button(score: u32, button: &Button) -> u32 {
    match (button, score) {
        (Button::Append(n), 0) => *n as u32,
        (Button::Multiply(_) | Button::Divide(_), 0) => 0,
        (Button::Append(n), s) => s * 10 + (*n as u32), // TODO: only single digit works
        (Button::Multiply(n), s) => s * (*n as u32),
        (Button::Divide(n), s) => s / (*n as u32),
        (Button::Oct, s) => format!("{s:o}").parse().unwrap(),
        (Button::Replace(a, b), s) => s.to_string().replace(a, b).parse().unwrap(),
        (Button::Backspace, s) => s / 10,
    }
}
