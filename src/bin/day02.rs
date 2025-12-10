use std::str::FromStr;

use aoc;

struct Range {
    start: u64,
    end: u64,
}

fn main() {
    let line = std::fs::read_to_string("input/day02.txt").unwrap();
    let ranges = line.split(",").map(|rng| rng.parse::<Range>().unwrap());

    let mut sum1 = 0;
    let mut sum2 = 0;

    for range in ranges {
        for n in range.start..=range.end {
            let n_str = n.to_string();

            // part 1
            if &n_str[..n_str.len() / 2] == &n_str[n_str.len() / 2..] {
                sum1 += n;
            }

            // part 2
            for len in 2..n_str.len() {
                if check_rep(&n_str, len) {
                    sum2 += n;
                    break;
                }
            }
        }
    }

    println!("Part 1: {sum1}");
    println!("Part l: {sum2}");
}

fn check_rep(n_str: &str, len: usize) -> bool {
    let substr = &n_str[..len];
    let n_str = &n_str[len..];

    for i in (0..n_str.len()).step_by(len) {
        if i + len > n_str.len() {
            return false;
        }
        if substr != &n_str[i..i + len] {
            return false;
        }
    }

    true
}

impl FromStr for Range {
    type Err = aoc::input::ParseAoCInputError<Self>;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut split = s.split("-");
        let start = split.next().unwrap().parse().unwrap();
        let end = split.next().unwrap().parse().unwrap();
        Ok(Range { start, end })
    }
}
