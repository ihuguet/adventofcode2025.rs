use aoc;
use std::collections::HashMap;

fn main() {
    let mut lines = aoc::input::read_lines("day07");

    let first_line = lines.by_ref().next().unwrap();
    let pos = first_line.chars().position(|ch| ch == 'S').unwrap();

    let mut count_splits = 0;
    let mut positions = HashMap::new();
    positions.insert(pos, 1u64);

    for line in lines {
        let mut new_positions = HashMap::with_capacity(positions.len());

        for (pos, timelines_count) in positions {
            if line.as_bytes()[pos] == b'^' {
                for p in [pos - 1, pos + 1] {
                    let prev_timelines_count = new_positions.entry(p).or_default();
                    *prev_timelines_count += timelines_count;
                }
                count_splits += 1;
            } else {
                let prev_timelines_count = new_positions.entry(pos).or_default();
                *prev_timelines_count += timelines_count;
            }
        }

        positions = new_positions;
    }

    let count_timelines: u64 = positions
        .into_iter()
        .map(|(_pos, timelines_count)| timelines_count)
        .sum();

    println!("Part 1: {count_splits}");
    println!("Part 2: {count_timelines}");
}
