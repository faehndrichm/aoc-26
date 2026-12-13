use std::{
    collections::HashMap,
    fs::{self},
    ops::Add,
    str::FromStr,
};

impl FromStr for Point {
    type Err = std::num::ParseIntError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (x, y) = s.split_once(',').ok_or("missing comma").unwrap(); // see note below
        Ok(Point(x.trim().parse()?, y.trim().parse()?))
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct Point(i32, i32);

impl Add for Point {
    type Output = Point;
    fn add(self, o: Point) -> Point {
        Point(self.0 + o.0, self.1 + o.1)
    }
}

#[derive(Clone)]
enum Instruction<'a> {
    At(Point),
    From(Point, &'a str),
    Between(&'a str, &'a str),
}

fn main() {
    let text = fs::read_to_string("input.txt").unwrap();
    let instructions: Vec<_> = text
        .lines()
        .map(|line| {
            if line.contains(" is at ") {
                let (key, point) = line.split_once(" is at ").unwrap();
                (key, Instruction::At(point.parse().unwrap()))
            } else if line.contains(" from ") {
                let (key, rem) = line.split_once(" is ").unwrap();
                let (point, to) = rem.split_once(" from ").unwrap();
                (key, Instruction::From(point.parse().unwrap(), to))
            } else if line.contains(" between ") {
                let (key, rem) = line.split_once(" is ").unwrap();
                let (from, to) = rem
                    .strip_prefix("between ")
                    .unwrap()
                    .split_once(" and ")
                    .unwrap();
                (key, Instruction::Between(from, to))
            } else {
                panic!("input problemo")
            }
        })
        .collect();

    let instr_map: HashMap<&str, Instruction> = instructions.iter().cloned().collect();
    let start = instr_map.get("SHOVEL").unwrap();
    let coord = calc_coord(start, &instr_map);
    println!("I: {},{}", coord.0, coord.1);

    let coord_x = solve_eqs(&instructions);
    println!("II: {},{}", coord_x.0, coord_x.1);
}

fn calc_coord(instr: &Instruction, instructions: &HashMap<&str, Instruction>) -> Point {
    match instr {
        Instruction::At(point) => *point,
        Instruction::From(point, from_key) => {
            *point + calc_coord(instructions.get(from_key).unwrap(), instructions)
        }
        Instruction::Between(from_key, to_key) => {
            let p1 = calc_coord(instructions.get(from_key).unwrap(), instructions);
            let p2 = calc_coord(instructions.get(to_key).unwrap(), instructions);
            let p1p2 = p1 + p2;
            Point(p1p2.0 / 2, p1p2.1 / 2)
        }
    }
}

fn solve_eqs(instructions: &Vec<(&str, Instruction)>) -> Point {
    let mut col_index = HashMap::new();
    col_index.insert("X", 0);

    loop {
        let mut changed = false;
        for (key, instruction) in instructions {
            match instruction {
                Instruction::At(_) => {
                    if col_index.contains_key(key) {
                        changed |= add(&mut col_index, key);
                    }
                }
                Instruction::From(_, from_key) => {
                    if col_index.contains_key(key) || col_index.contains_key(from_key) {
                        changed |= add(&mut col_index, key);
                        changed |= add(&mut col_index, from_key);
                    }
                }
                Instruction::Between(from_key, to_key) => {
                    if col_index.contains_key(key)
                        || col_index.contains_key(from_key)
                        || col_index.contains_key(to_key)
                    {
                        changed |= add(&mut col_index, key);
                        changed |= add(&mut col_index, from_key);
                        changed |= add(&mut col_index, to_key);
                    }
                }
            }
        }
        if !changed {
            break;
        }
    }

    let instructions: Vec<&(&str, Instruction)> = instructions
        .iter()
        .filter(|(key, _)| col_index.contains_key(key))
        .collect();

    let mut matrix_x: Vec<Vec<f64>> = Vec::new();
    let mut matrix_y: Vec<Vec<f64>> = Vec::new();

    let var_count = col_index.len(); // should be minus one but plus the result col = +1
    let col_count = var_count + 1; // should be minus one but plus the result col = +1

    for (key, instruction) in instructions {
        let mut row_x: Vec<f64> = vec![0.0; col_count];
        let mut row_y: Vec<f64> = vec![0.0; col_count];

        let key_idx = *col_index.get(key).unwrap();

        match instruction {
            Instruction::At(p) => {
                row_x[key_idx] = 1.0;
                row_y[key_idx] = 1.0;

                row_x[var_count] = p.0 as f64;
                row_y[var_count] = p.1 as f64;
            }
            Instruction::From(p, from_key) => {
                let from_key_idx = *col_index.get(from_key).unwrap();

                row_x[key_idx] = 1.0;
                row_y[key_idx] = 1.0;

                row_x[from_key_idx] = -1.0;
                row_y[from_key_idx] = -1.0;

                row_x[var_count] = p.0 as f64;
                row_y[var_count] = p.1 as f64;
            }
            Instruction::Between(from_key, to_key) => {
                let from_key_idx = *col_index.get(from_key).unwrap();
                let to_key_idx = *col_index.get(to_key).unwrap();

                row_x[key_idx] = 2.0;
                row_y[key_idx] = 2.0;

                row_x[from_key_idx] = -1.0;
                row_y[from_key_idx] = -1.0;

                row_x[to_key_idx] = -1.0;
                row_y[to_key_idx] = -1.0;
            }
        }
        matrix_x.push(row_x);
        matrix_y.push(row_y);
    }

    let x = solve_matrix(matrix_x);
    let y = solve_matrix(matrix_y);
    Point(x as i32, y as i32)
}

fn solve_matrix(mut matrix: Vec<Vec<f64>>) -> f64 {
    let mut row = 0;
    let cols = matrix.first().unwrap().len() - 1;
    for c in 0..cols {
        let mut max_row_idx: Option<usize> = None;
        let mut max = 1e-9;
        for r in row..matrix.len() {
            if matrix[r][c].abs() > max {
                max = matrix[r][c].abs();
                max_row_idx = Some(r);
            }
        }
        let Some(idx) = max_row_idx else {
            continue; // no pivot in this column
        };

        matrix.swap(row, idx);

        let d = matrix[row][c];
        for cc in c..=cols {
            matrix[row][cc] /= d;
        }

        for r in 0..matrix.len() {
            if r == row {
                continue;
            }
            let f = matrix[r][c];
            if f == 0.0 {
                continue;
            }
            for cc in c..=cols {
                matrix[r][cc] -= f * matrix[row][cc];
            }
        }
        row += 1;
    }

    matrix[0][cols]
}

fn add<'a>(col: &mut HashMap<&'a str, usize>, key: &'a str) -> bool {
    let next = col.len();
    col.entry(key).or_insert(next);
    col.len() > next
}
