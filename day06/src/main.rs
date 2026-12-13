use std::{
    collections::{HashMap, HashSet},
    fs::File,
    io::{BufRead, BufReader},
};
fn main() {
    let reader = BufReader::new(File::open("input.txt").unwrap());

    let input: Vec<(u32, Vec<u32>)> = reader
        .lines()
        .map_while(Result::ok)
        .map(|line| {
            let (src, dests) = line.split_once('-').unwrap();
            (
                src.parse().unwrap(),
                dests.split(',').map(|d| d.parse().unwrap()).collect(),
            )
        })
        .collect();

    let mut graph: HashMap<u32, HashSet<u32>> = HashMap::new();
    for (src, dests) in input {
        for dst in dests {
            graph.entry(src).or_default().insert(dst);
            graph.entry(dst).or_default().insert(src);
        }
    }
    for (&src, nodes) in graph.iter() {
        if nodes.len() == 2 {
            println!("corner: {src}: {nodes:?}");
            let mut grid = get_middle(&graph, src);
            let middle = (grid.len() - 1) / 2;
            println!("middle: {}", grid[middle][middle]);

            solve_vecs(&grid);
            for row in grid.iter_mut() {
                row.reverse();
            }
            solve_vecs(&grid);
        }
    }
}

fn solve_vecs(grid: &Vec<Vec<u32>>) {
    let a = get_coords(grid, 1).unwrap();
    let b = get_coords(grid, 2).unwrap();
    let c = get_coords(grid, 3).unwrap();
    let ra = (47, 30);
    let rb = (29, 59);
    let rc = (56, 35);

    if same_dir(a, b, ra, rb) && same_dir(b, c, rb, rc) && same_dir(c, a, rc, ra) {
        let diff = (ra.0 - a.0, ra.1 - a.1);

        let d = get_coords(grid, 2026).unwrap();
        let rd = (d.0 + diff.0, d.1 + diff.1);

        println!("1 - 47,30: {:?}", a);
        println!("2 - 29,59: {:?}", b);
        println!("3 - 56,35: {:?}", c);
        println!("2026 - {:?}: {:?}", rd, d);
    }
}

fn same_dir(a: (usize, usize), b: (usize, usize), c: (usize, usize), d: (usize, usize)) -> bool {
    let u = (b.0 as i64 - a.0 as i64, b.1 as i64 - a.1 as i64);
    let v = (d.0 as i64 - c.0 as i64, d.1 as i64 - c.1 as i64);

    if u == (0, 0) || v == (0, 0) {
        return u == v; // zero vectors only match each other
    }
    u.0 * v.1 - u.1 * v.0 == 0               // parallel
        && u.0 * v.0 + u.1 * v.1 > 0 // same way, not opposite
}

fn get_coords(grid: &Vec<Vec<u32>>, id: u32) -> Option<(usize, usize)> {
    for (x, row) in grid.iter().enumerate() {
        for (y, &node) in row.iter().enumerate() {
            if node == id {
                return Some((x, y));
            }
        }
    }
    None
}

fn get_middle(graph: &HashMap<u32, HashSet<u32>>, corner: u32) -> Vec<Vec<u32>> {
    let mut current = corner;
    let mut visited = HashSet::from([current]);

    let mut grid: Vec<Vec<u32>> = Vec::from([Vec::from([current])]);

    // first phase scan one edges
    while let Some(neighbours) = graph.get(&current) {
        let Some(&next) = neighbours
            .iter()
            .filter(|n| !visited.contains(n))
            .min_by_key(|&&n| {
                (
                    graph.get(&n).unwrap().len(), // pick corner and edges first
                    n,
                )
            })
        else {
            break;
        };

        visited.insert(next);
        current = next;

        grid[0].push(next);

        let next_n_count = graph.get(&next).unwrap().len();
        if next_n_count == 2 {
            break; // we found the second corner
        }
    }

    let grid_len = grid.first().unwrap().len();

    grid.push(Vec::new());
    let mut grid_row_count = 1;
    let mut odd = true;
    while let Some(neighbours) = graph.get(&current) {
        let Some(&next) = neighbours
            .iter()
            .filter(|n| !visited.contains(n))
            .max_by_key(|&&n| {
                (
                    visited_count(graph, &visited, n), // pick most visited nieghs
                    n,
                )
            })
        else {
            break;
        };

        visited.insert(next);
        current = next;

        if grid[grid_row_count].len() == grid_len {
            grid_row_count += 1;
            grid.push(Vec::new());
            odd = !odd;
        }

        if odd {
            grid[grid_row_count].insert(0, next);
        } else {
            grid[grid_row_count].push(next);
        }
    }
    grid
}

fn visited_count(graph: &HashMap<u32, HashSet<u32>>, visited: &HashSet<u32>, n: u32) -> usize {
    graph[&n].iter().filter(|m| visited.contains(m)).count()
}
