use aoc;

fn main() {
    let mut sum1 = 0;
    let mut sum2 = 0;

    for line in aoc::input::read_lines("day03") {
        sum1 += get_max_num(&line, 2);
        sum2 += get_max_num(&line, 12);
    }

    println!("Part 1: {sum1}");
    println!("Part 2: {sum2}");
}

fn get_max_num(mut line: &str, n_digits: usize) -> u64 {
    let mut n_string = String::with_capacity(n_digits);
    for n_digit in (0..n_digits).rev() {
        let (pos, ch) = get_first_max_ch(&line[..line.len() - n_digit]);
        n_string.push(ch);
        line = &line[pos + 1..];
    }
    n_string.parse().unwrap()
}

fn get_first_max_ch(n_str: &str) -> (usize, char) {
    n_str.char_indices().fold(
        (0, '\0'),
        |result, curr| {
            if curr.1 > result.1 { curr } else { result }
        },
    )
}
