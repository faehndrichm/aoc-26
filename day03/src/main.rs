use std::{
    collections::HashSet,
    fs::File,
    io::{BufRead, BufReader},
};

type Point = (usize, usize);

fn main() {
    let reader = BufReader::new(File::open("input.txt").unwrap());

    let map: Vec<Vec<bool>> = reader
        .lines()
        .map_while(Result::ok)
        .map(|line| line.chars().map(|c| c == '#').collect())
        .collect();

    let len = map.len();

    let mut found = HashSet::new();
    let mut count = 0;
    for x in 0..len {
        for y in 0..len {
            if !map[x][y] {
                continue;
            }

            let D = (x, y);
            // println!("{:?}", D);
            for d in 1..len {
                for r in 0..len {
                    // rotated left
                    let a = r; // during rotation the anchor point moves
                    let A = (x + r, y + d - a);
                    let B = (x + d, y + d - r - a);
                    let C = (x + d - r, y - a);
                    if check_chords(A, len) || check_chords(B, len) || check_chords(C, len) {
                        continue;
                    }
                    // println!(
                    //     "A: {:?}, B: {:?}, C: {:?}, D:{:?}, size: {}, rotate: {}",
                    //     A, B, C, D, d, r
                    // );
                    if map[A.0][A.1] && map[B.0][B.1] && map[C.0][C.1] {
                        //println!("yes");
                        if found.insert(get_key(&[A, B, C, D])) {
                            count += 1;
                        }
                    }
                }
            }
        }
    }
    println!("{}", count);
}

fn check_chords(A: Point, len: usize) -> bool {
    A.0 >= len || A.1 >= len
}

fn get_key(c: &[Point; 4]) -> [Point; 4] {
    let mut k = *c;
    k.sort();
    k
}
