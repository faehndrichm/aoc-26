use std::{
    fs::File,
    io::{BufRead, BufReader},
};

use std::fmt;

type Position = (usize, usize);

impl fmt::Display for Tile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        use Dir::*;
        let c = match self {
            Tile::Obstacle => '#',
            Tile::Unknown => '.',
            Tile::Trace(a, b) => match (a, b) {
                (Up, Down) | (Down, Up) => '|',
                (Left, Right) | (Right, Left) => '-',
                (Right, Down) | (Down, Right) => 'F',
                (Left, Down) | (Down, Left) => '7',
                (Right, Up) | (Up, Right) => 'L',
                (Left, Up) | (Up, Left) => 'J',
                _ => '?', // same direction twice
            },
            // add any other Tile variants you have here
        };
        write!(f, "{c}")
    }
}
#[derive(PartialEq, Eq, Clone, Copy, Debug)]
enum Dir {
    Left,
    Right,
    Up,
    Down,
}

#[derive(PartialEq, Eq, Clone, Copy, Debug)]
enum Tile {
    Trace(Dir, Dir),
    Obstacle,
    Unknown,
}

impl Tile {
    fn is_connected(self, dir: Dir) -> bool {
        match self {
            Tile::Obstacle => false,
            Tile::Unknown => false,
            Tile::Trace(a, b) => a.connects(dir) || b.connects(dir),
        }
    }
}

impl Dir {
    const ALL: [Dir; 4] = [Dir::Up, Dir::Down, Dir::Left, Dir::Right];

    fn connects(self, dir: Dir) -> bool {
        match (self, dir) {
            (Dir::Left, Dir::Right) => true,
            (Dir::Right, Dir::Left) => true,
            (Dir::Up, Dir::Down) => true,
            (Dir::Down, Dir::Up) => true,
            _ => false,
        }
    }

    fn step(self, r: usize, c: usize, size: usize) -> Option<(usize, usize)> {
        match self {
            Dir::Up => r.checked_sub(1).map(|r| (r, c)),
            Dir::Down => (r + 1 < size).then(|| (r + 1, c)),
            Dir::Left => c.checked_sub(1).map(|c| (r, c)),
            Dir::Right => (c + 1 < size).then(|| (r, c + 1)),
        }
    }
}

fn main() {
    let reader = BufReader::new(File::open("input.txt").unwrap());

    let mut map: Vec<Vec<Tile>> = reader
        .lines()
        .map_while(Result::ok)
        .map(|line| {
            line.chars()
                .map(|c| match c {
                    '#' => Tile::Obstacle,
                    '.' => Tile::Unknown,
                    '|' => Tile::Trace(Dir::Up, Dir::Down),
                    '-' => Tile::Trace(Dir::Left, Dir::Right),
                    'F' => Tile::Trace(Dir::Right, Dir::Down),
                    '7' => Tile::Trace(Dir::Left, Dir::Down),
                    'L' => Tile::Trace(Dir::Right, Dir::Up),
                    'J' => Tile::Trace(Dir::Left, Dir::Up),
                    _ => panic!("unexcpected tile!"),
                })
                .collect()
        })
        .collect();

    let size = map.len();

    complete_pipes(&mut map);

    let res1 = grade(&map);
    println!("I: {res1}");

    let cycle_length = map
        .iter()
        .flatten()
        .filter(|&&t| t != Tile::Obstacle)
        .count();

    loop {
        let mut changed = false;
        for r in 0..size {
            for c in 0..size {
                let tile = map[r][c];

                if tile != Tile::Unknown {
                    continue;
                }

                let mut open = Vec::new();
                let mut unknown = Vec::new();

                for d in Dir::ALL {
                    let Some((nr, nc)) = d.step(r, c, size) else {
                        continue;
                    };
                    let t = map[nr][nc];
                    if t.is_connected(d) {
                        open.push(d);
                    }
                    if t == Tile::Unknown {
                        unknown.push(d);
                    }
                }

                // only try thoose were we have one fixed connection
                if open.len() != 1 {
                    continue;
                }

                let mut possible_traces = Vec::new();
                for u in unknown {
                    let mut possible_map = map.clone();
                    let trace = Tile::Trace(open[0], u);
                    possible_map[r][c] = trace;

                    if !has_cycle_or_invalid((r, c), &mut possible_map, size, cycle_length) {
                        possible_traces.push(trace);
                    }
                }

                if possible_traces.len() == 1 {
                    println!("{r},{c} resolved bc others are circle");
                    map[r][c] = possible_traces[0];
                    changed = true;
                }
            }
        }
        println!("circles resolved");
        grade(&map);
        complete_pipes(&mut map);
        println!("traces completed");
        grade(&map);

        if !changed {
            break;
        }
    }

    let res2 = grade(&map);
    println!("II: {res2}");
}

fn complete_pipes(map: &mut Vec<Vec<Tile>>) {
    let size = map.len();
    loop {
        let mut changed = false;
        for r in 0..size {
            for c in 0..size {
                let tile = map[r][c];

                if tile != Tile::Unknown {
                    continue;
                }

                let mut open = Vec::new();
                let mut unknown = Vec::new();

                for d in Dir::ALL {
                    let Some((nr, nc)) = d.step(r, c, size) else {
                        continue;
                    };
                    let t = map[nr][nc];
                    if t.is_connected(d) {
                        open.push(d);
                    }
                    if t == Tile::Unknown {
                        unknown.push(d);
                    }
                }

                if let [a, b] = open[..] {
                    map[r][c] = Tile::Trace(a, b);
                    changed = true;
                    continue;
                }

                if let [a, b] = unknown[..]
                    && open.is_empty()
                {
                    map[r][c] = Tile::Trace(a, b);
                    changed = true;
                    continue;
                }

                if let [a] = unknown[..]
                    && let [b] = open[..]
                {
                    map[r][c] = Tile::Trace(a, b);
                    changed = true;
                    continue;
                }
            }
        }
        if !changed {
            break;
        }
    }
}
fn has_cycle_or_invalid(
    start_pos: Position,
    map: &mut [Vec<Tile>],
    size: usize,
    total_count: usize,
) -> bool {
    let mut pos = start_pos;
    let mut last_pos: Option<Position> = None;
    let mut count = 1;
    loop {
        match map[pos.0][pos.1] {
            Tile::Unknown => {
                let mut open = Vec::new();
                let mut unknown = Vec::new();
                for d in Dir::ALL {
                    let Some((nr, nc)) = d.step(pos.0, pos.1, size) else {
                        continue;
                    };
                    let t = map[nr][nc];
                    if t.is_connected(d) {
                        open.push(d);
                    }
                    if t == Tile::Unknown {
                        unknown.push(d);
                    }
                }

                map[pos.0][pos.1] = match (open.len(), unknown.len()) {
                    (o, u) if o > 2 || o + u < 2 => return true, // no option fits: invalid
                    (2, _) => Tile::Trace(open[0], open[1]),
                    (1, 1) => Tile::Trace(open[0], unknown[0]),
                    (0, 2) => Tile::Trace(unknown[0], unknown[1]),
                    _ => return false, // several options: no cycle and valid
                };
                // exactly one option: fitted, loop again and walk through it
            }
            Tile::Obstacle => {
                return true;
            }
            Tile::Trace(a, b) => {
                let na = a.step(pos.0, pos.1, size);
                let nb = b.step(pos.0, pos.1, size);

                let next = if na != last_pos { na } else { nb };
                let Some(next) = next else { return true }; // no next

                if next == start_pos {
                    return count != total_count; // cycle
                }

                last_pos = Some(pos);
                pos = next;
                count += 1;
            }
        }
    }
}

fn grade(map: &[Vec<Tile>]) -> usize {
    let size = map.len();
    let mut sum = 0;
    for r in 0..size {
        for c in 0..size {
            let factor = 1 + r + c * 1000;
            let tile = map[r][c];
            let base = match tile {
                Tile::Trace(a, b) => match (a, b) {
                    (Dir::Up, Dir::Down) | (Dir::Down, Dir::Up) => 2,
                    (Dir::Left, Dir::Right) | (Dir::Right, Dir::Left) => 3,
                    (Dir::Right, Dir::Down) | (Dir::Down, Dir::Right) => 5,
                    (Dir::Left, Dir::Down) | (Dir::Down, Dir::Left) => 7,
                    (Dir::Right, Dir::Up) | (Dir::Up, Dir::Right) => 11,
                    (Dir::Left, Dir::Up) | (Dir::Up, Dir::Left) => 13,
                    _ => 0,
                },
                _ => 0,
            };
            sum += base * factor;

            print!("{tile}");
        }
        println!();
    }
    println!();

    let count = map
        .iter()
        .flatten()
        .filter(|&t| *t == Tile::Unknown)
        .count();
    println!("Unknowns left: {count}");

    println!();
    sum
}
