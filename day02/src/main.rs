use std::collections::HashMap;
fn main() {
    let input = std::fs::read_to_string("input.txt").unwrap();

    let mut program: Vec<char> = input.trim().chars().collect();
    let total = solve(&program);

    println!("I: {}", total);

    let order = "rvbgyo";
    let index = build_index(order);
    program.sort_by_key(|c| index.get(c));
    println!("II: {:?}", program);

    let total_opt = solve(&program);
    println!("II: {}", total_opt);
}

fn solve(program: &Vec<char>) -> usize {
    let map = "roygbv";
    let index = build_index(map);
    let len = map.len();

    let mut pos = 0;
    let mut total = 0;
    for cmd in program {
        // print!("{}", cmd);
        let char_idx = *index.get(cmd).unwrap();
        let diff = if char_idx > pos {
            char_idx - pos
        } else {
            len - pos + char_idx
        };
        // println!("{}", diff);
        total += diff;
        pos = total % len;
    }
    total
}

fn build_index(str: &str) -> HashMap<char, usize> {
    let map: Vec<char> = str.chars().collect();
    let mut index: HashMap<_, usize> = HashMap::new();
    for (i, &m) in map.iter().enumerate() {
        println!("{}-{}", i, m);
        index.insert(m, i);
    }
    index
}
