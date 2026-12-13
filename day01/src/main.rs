use std::{
    collections::HashMap,
    fs::File,
    io::{BufRead, BufReader},
};
fn main() {
    let reader = BufReader::new(File::open("input.txt").unwrap());

    let input: Vec<u32> = reader
        .lines()
        .map_while(Result::ok)
        .map(|line| line.trim().parse().unwrap())
        .collect();

    let mut dict = HashMap::new();
    for n in input {
        *dict.entry(n).or_insert(0) += 1;
    }

    let mut counts: Vec<(u32, usize)> = dict.into_iter().collect();
    counts.sort_by_key(|&(_, count)| std::cmp::Reverse(count));

    let top = counts.iter().take(3).map(|(k, _)| k).product::<u32>();
    let worst = counts.iter().rev().take(3).map(|(k, _)| k).product::<u32>();

    println!("I: {}", top);
    println!("II: {}", worst);
}
