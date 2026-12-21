use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap},
    fs,
};

type Position = (usize, usize);

#[derive(Clone)]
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

    let mut regions2: Vec<Region> = regions.clone();

    let sum: u64 = regions
        .iter_mut()
        .enumerate()
        .map(|(i, region)| {
            let (val, s) = solve_region(region);
            regions2[i].shelters = s;
            val as u64
        })
        .product();

    println!("I: {sum}");

    let sum: u64 = regions2
        .iter_mut()
        .map(|region: &mut Region| solve_regions_broadcast(region) as u64)
        .product();

    println!("II: {sum}");
}

fn solve_regions_broadcast(region: &mut Region) -> u32 {
    let start_positions = region.robots.clone();
    let targets = region.shelters.clone();

    let mut g_score: HashMap<Vec<Position>, u32> = HashMap::new();
    g_score.insert(start_positions.clone(), 0);

    let mut queue: BinaryHeap<Reverse<(u32, u32, Vec<Position>)>> = BinaryHeap::new();
    queue.push(Reverse((0, 0, start_positions)));

    let mut goal_f = None;

    let mut counter = 0;

    while let Some(Reverse((_f, g, positions))) = queue.pop() {
        counter += 1;
        if counter % 1_000_000 == 0 {
            println!("steps: {counter}");
        }
        //print_map_with(&region.map, &positions, &targets, &[]);
        // println!("pq: {:?}", queue);
        if positions == targets {
            goal_f = Some(g);
            break;
        }

        if let Some(score) = g_score.get(&positions)
            && g > *score
        {
            continue;
        }

        for (d0, d1) in DIRS {
            let new_position: Vec<Position> = positions
                .iter()
                .map(|&p| {
                    let np = ((p.0 as i32 + d0) as usize, (p.1 as i32 + d1) as usize);
                    if region.map[np.0][np.1] { np } else { p } // wall -> stay put
                })
                .collect();

            if new_position.iter().all(|p| !region.map[p.0][p.1]) {
                continue; // all hit a wall -> no-op
            }

            let new_g = g + 1;

            if let Some(score) = g_score.get(&new_position)
                && new_g >= *score
            {
                continue;
            }
            let h: u32 = new_position
                .iter()
                .zip(&targets)
                .map(|(&p, &t)| distance(p, t))
                .max()
                .unwrap_or(0);
            let new_f = new_g + h;

            g_score.insert(new_position.clone(), new_g);
            queue.push(Reverse((new_f, new_g, new_position)));
        }
    }

    println!("Solved: {}", goal_f.unwrap());
    goal_f.unwrap()
}

fn solve_region(region: &mut Region) -> (u32, Vec<Position>) {
    let mut total_distance = 0;
    let mut sorted_shelters = Vec::new();
    for robot in region.robots.iter() {
        let mut found = false;
        for j in 0..region.shelters.len() {
            let shelter = region.shelters[j];
            if let Some(dist) = shortest_path(*robot, shelter, &region.map) {
                total_distance += dist;
                found = true;
                let s = region.shelters.remove(j);
                sorted_shelters.push(s);
                break;
            }
        }
        if !found {
            panic!("Did not find solution for robot at {:?}", robot);
        }
    }
    (total_distance, sorted_shelters)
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
        // println!("pq: {:?}", queue);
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
            let new_pos = (n0 as usize, n1 as usize);

            if !map[new_pos.0][new_pos.1] {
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
    robots: &[(usize, usize)],
    shelters: &[(usize, usize)],
    path: &[(usize, usize)],
) {
    for (r, row) in map.iter().enumerate() {
        let line: String = row
            .iter()
            .enumerate()
            .map(|(c, &open)| {
                let p = (r, c);
                if robots.contains(&p) && shelters.contains(&p) {
                    '$'
                }
                // robot on a shelter
                else if robots.contains(&p) {
                    '@'
                } else if shelters.contains(&p) {
                    'S'
                } else if path.contains(&p) {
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
