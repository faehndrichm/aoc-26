use std::fs;

fn main() {
    let text = fs::read_to_string("input.txt").unwrap();
    let lines: Vec<_> = text.lines().collect();
    let seed = lines.first().unwrap().strip_prefix("Seed: ").unwrap();
    let mut pw_start: usize = lines
        .get(1)
        .unwrap()
        .strip_prefix("Password start: ")
        .unwrap()
        .parse()
        .unwrap();
    let pw_length: usize = lines
        .get(2)
        .unwrap()
        .strip_prefix("Password length: ")
        .unwrap()
        .parse()
        .unwrap();

    let mut s: Vec<char> = seed.chars().collect();
    let mut n = 1;
    loop {
        let slice = &mut s[n - 1..n + n - 1].to_vec();
        slice.reverse();
        //println!("{slice:?}");
        s.append(slice);
        if s.len() > pw_start + pw_length {
            break;
        }
        n += 1;
    }

    let pw: String = s[pw_start - 1..pw_start + pw_length - 1].iter().collect();
    println!("I: {pw}");

    pw_start += 100000000000000;

    let seed_chars: Vec<_> = seed.chars().collect();
    let seed_len = seed.len();
    let mut chars = Vec::new();
    for i in 0..pw_length {
        let mut target = pw_start + i;
        loop {
            let mut sum_n = 0;
            for n in 1..=1_000_000_000 {
                sum_n += n;
                let right = seed_len + sum_n;
                let left = n; // actually it is n-1, but +1 to select the first character of
                // the next sequence

                if right >= target {
                    let offset = right - target;
                    target = left + offset;
                    break;
                }
            }

            if target <= seed_len {
                let c = seed_chars[target - 1];
                chars.push(c);
                break;
            }
        }
    }

    let pw: String = chars.iter().collect();
    println!("II: {pw}");
}
