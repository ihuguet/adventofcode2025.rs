use aoc;
use std::ops::RangeInclusive;

fn main() {
    let (mut ranges, ids) = parse_input();
    ranges.sort_by_key(|rng| *rng.start());
    println!("Part 1: {}", part1(&ranges, &ids));
    println!("Part 2: {}", part2(&ranges));
}

fn part1(ranges: &[RangeInclusive<u64>], ids: &[u64]) -> usize {
    ids.into_iter()
        .filter(|id| is_in_range(**id, &ranges))
        .count()
}

fn part2(ranges: &[RangeInclusive<u64>]) -> u64 {
    let mut merged_ranges = Vec::new();

    for rng in ranges {
        if let Some(curr_to_merge) = get_mergeable(&mut merged_ranges, rng) {
            *curr_to_merge = ranges_merge(curr_to_merge, rng);
        } else {
            merged_ranges.push(rng.clone());
        }
    }

    merged_ranges
        .into_iter()
        .map(|rng| *rng.end() - *rng.start() + 1)
        .sum()
}

fn is_in_range(id: u64, ranges: &[RangeInclusive<u64>]) -> bool {
    for rng in ranges {
        if rng.contains(&id) {
            return true;
        }
    }
    false
}

fn get_mergeable<'a>(
    merged_ranges: &'a mut [RangeInclusive<u64>],
    rng: &RangeInclusive<u64>,
) -> Option<&'a mut RangeInclusive<u64>> {
    for merged_rng in merged_ranges {
        if merged_rng.contains(rng.start()) || merged_rng.contains(rng.end()) {
            return Some(merged_rng);
        }
    }
    None
}

fn ranges_merge(to: &RangeInclusive<u64>, from: &RangeInclusive<u64>) -> RangeInclusive<u64> {
    let start = *to.start().min(from.start());
    let end = *to.end().max(from.end());
    start..=end
}

fn parse_input() -> (Vec<RangeInclusive<u64>>, Vec<u64>) {
    let mut lines = aoc::input::read_lines("day05");

    let ranges = lines
        .by_ref()
        .take_while(|line| line != "")
        .map(|line| {
            let mut split = line.split("-");
            let n1 = split.next().unwrap().parse().unwrap();
            let n2 = split.next().unwrap().parse().unwrap();
            n1..=n2
        })
        .collect();

    let ids = lines.map(|line| line.parse().unwrap()).collect();

    (ranges, ids)
}
