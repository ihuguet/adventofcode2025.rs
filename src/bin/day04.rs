use aoc;

const EMPTY: i8 = i8::MAX;

fn main() {
    let mut counts = read_input();

    for y in 0..counts.len() {
        for x in 0..counts[y].len() {
            if counts[y][x] != EMPTY {
                modify_adjs(&mut counts, y, x, 1);
            }
        }
    }

    let result1 = counts.iter().flatten().filter(|count| **count < 4).count();
    println!("Part 1: {result1}");

    let mut result2 = 0;
    while let removed = remove_accessibles(&mut counts)
        && removed > 0
    {
        result2 += removed;
    }
    println!("Part 2: {result2}");
}

fn modify_adjs(counts: &mut Vec<Vec<i8>>, y: usize, x: usize, val_to_add: i8) {
    let y = y as isize;
    let x = x as isize;
    let y_len = counts.len() as isize;
    let x_len = counts[0].len() as isize;

    for y_tgt in y - 1..=y + 1 {
        for x_tgt in x - 1..=x + 1 {
            if y_tgt < 0 || y_tgt >= y_len || x_tgt < 0 || x_tgt >= x_len {
                // out of bounds
                continue;
            }
            if y_tgt == y && x_tgt == x {
                // it's the destination point
                continue;
            }

            let cell = &mut counts[y_tgt as usize][x_tgt as usize];
            if *cell != EMPTY {
                *cell += val_to_add;
            }
        }
    }
}

fn remove_accessibles(counts: &mut Vec<Vec<i8>>) -> u32 {
    let mut removed = 0;

    for y in 0..counts.len() {
        for x in 0..counts[y].len() {
            if counts[y][x] < 4 {
                counts[y][x] = EMPTY;
                modify_adjs(counts, y, x, -1);
                removed += 1;
            }
        }
    }

    removed
}

fn read_input() -> Vec<Vec<i8>> {
    aoc::input::read_lines("day04")
        .map(|line| {
            line.chars()
                .map(|ch| if ch == '@' { 0 } else { EMPTY })
                .collect()
        })
        .collect()
}
