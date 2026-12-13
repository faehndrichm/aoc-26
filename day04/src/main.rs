use std::{
    fs::File,
    io::{BufRead, BufReader},
};
fn main() {
    let reader = BufReader::new(File::open("input.txt").unwrap());

    let input: Vec<Vec<u8>> = reader
        .lines()
        .map_while(Result::ok)
        .map(|line| line.trim().bytes().collect())
        .collect();

    let mut result = 0;
    for pattern in input {
        'outer: for size in 16..20000 {
            let mut solutions = vec![0; size];
            for chunk in pattern.chunks(size) {
                for (i, &c) in chunk.iter().enumerate() {
                    if c != b'?' {
                        if solutions[i] == 0 {
                            solutions[i] = c;
                        } else if solutions[i] != c {
                            continue 'outer;
                        }
                    }
                }
            }
            result += size;
            break 'outer;
        }
    }
    println!("I + II: {}", result);
}
