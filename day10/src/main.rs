use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap},
    fs,
};

type Position = (usize, usize);

struct Region {
    map: Vec<Vec<bool>>,
    robots: Vec<Position>,
    shelters: Vec<Position>,
}

impl Region {
    fn new(map: Vec<Vec<bool>>, robots: Vec<Position>, shelters: Vec<Position>) -> Region {
        Region {
            map,
            robots,
            shelters,
        }
    }
}

fn main() {
    let text = fs::read_to_string("input.txt").unwrap();

    let mut regions: Vec<Region> = text
        .split("\n\n")
        .map(|s| {
            let mut map = Vec::new();
            let mut robots = Vec::new();
            let mut shelters = Vec::new();
            for (ri, line) in s.lines().enumerate() {
                let mut row = Vec::new();
                for (ci, c) in line.chars().enumerate() {
                    let is_moveable = match c {
                        '.' => true,
                        '@' => {
                            robots.push((ri, ci));
                            true
                        }
                        'S' => {
                            shelters.push((ri, ci));
                            true
                        }
                        '#' => false,
                        _ => panic!("invalid character in input"),
                    };
                    row.push(is_moveable);
                }
                map.push(row);
            }
            Region::new(map, robots, shelters)
        })
        .collect();

    let sum: u64 = regions
        .iter_mut()
        .map(|region: &mut Region| solve_region(region) as u64)
        .product();

    println!("I: {sum}");

    // let sum: u64 = regions
    //     .iter_mut()
    //     .map(|region: &mut Region| solve_regions_broadcast(region) as u64)
    //     .product();
    //
    // println!("II: {sum}");
}

fn solve_region(region: &mut Region) -> u32 {
    let mut total_distance = 0;
    for robot in region.robots.iter() {
        println!("robot: {:?}", robot);
        let mut found = false;
        for j in 0..region.shelters.len() {
            println!("Try shelter: {:?}", region.shelters[j]);
            let shelter = region.shelters[j];
            if let Some(dist) = shortest_path(*robot, shelter, &region.map) {
                println!("found solution, remove shelter: {:?}", region.shelters[j]);
                total_distance += dist;
                found = true;
                region.shelters.remove(j);
                break;
            }
        }
        if !found {
            panic!("Did not find solution for robot at {:?}", robot);
        }
    }
    total_distance
}

const DIRS: [(i32, i32); 4] = [(0, -1), (0, 1), (-1, 0), (1, 0)];

fn shortest_path(start: Position, target: Position, map: &Vec<Vec<bool>>) -> Option<u32> {
    let height = map.len();
    let width = map[0].len();

    let mut g_score = vec![vec![u32::MAX; width]; height];
    g_score[start.0][start.1] = 0;

    let mut queue: BinaryHeap<Reverse<(u32, u32, Position)>> = BinaryHeap::new();
    queue.push(Reverse((0, 0, start)));

    let mut goal_f = None;
    while let Some(Reverse((_f, g, pos))) = queue.pop() {
        //print_map_with(map, pos, target, &[]);
        println!("pq: {:?}", queue);
        if pos == target {
            goal_f = Some(g);
            break;
        }

        if g > g_score[pos.0][pos.1] {
            continue;
        }

        for (d0, d1) in DIRS {
            let n0 = pos.0 as i32 + d0;
            let n1 = pos.1 as i32 + d1;
            if n0 < 0 || n1 < 0 || n0 >= height as i32 || n1 >= width as i32 {
                println!("{n0},{n1} out of bounds");
                continue;
            }
            let new_pos = (n0 as usize, n1 as usize);

            if !map[new_pos.0][new_pos.1] {
                println!("{n0},{n1} hit wall");
                continue; // hit a wall
            }

            let new_g = g + 1;

            if new_g > g_score[new_pos.0][new_pos.1] {
                continue;
            }
            g_score[new_pos.0][new_pos.1] = new_g;
            let new_f = new_g + distance(new_pos, target);
            queue.push(Reverse((new_f, new_g, new_pos)));
        }
    }

    goal_f
}

fn distance(from: Position, to: Position) -> u32 {
    (from.0.abs_diff(to.0) + from.1.abs_diff(to.1))
        .try_into()
        .unwrap()
}

fn print_map_with(
    map: &Vec<Vec<bool>>,
    robot: (usize, usize),
    shelter: (usize, usize),
    path: &[(usize, usize)],
) {
    for (r, row) in map.iter().enumerate() {
        let line: String = row
            .iter()
            .enumerate()
            .map(|(c, &open)| {
                if (r, c) == robot {
                    '@'
                } else if shelter == (r, c) {
                    'S'
                } else if path.contains(&(r, c)) {
                    '*'
                } else if open {
                    '.'
                } else {
                    '#'
                }
            })
            .collect();
        println!("{line}");
    }
}
