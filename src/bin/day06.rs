use aoc;

fn main() {
    let lines: Vec<String> = aoc::input::read_lines("day06").collect();
    let len = lines.iter().map(|line| line.len()).max().unwrap();

    let mut result1 = 0;
    let mut result2 = 0;
    let mut i = 0;

    while i < len {
        // get the start and end positions of the next column
        let start = get_col_start(&lines[..lines.len() - 1], i, len);
        let end = get_col_end(&lines[..lines.len() - 1], start, len);
        let col_width = end - start;

        let mut nums1: Vec<u64> = Vec::with_capacity(lines.len() - 1);
        let mut nums2 = vec![String::new(); col_width];

        for line in &lines[..lines.len() - 1] {
            // nums1 are the numbers in horizontal dir
            nums1.push(line[start..end].trim().parse().unwrap());

            // nums2 are the numbers in vertical dir. We don't parse here, just get the strings.
            for (j, ch) in line[start..end].char_indices() {
                nums2[j].push(ch);
            }
        }

        // now parse nums2
        let nums2: Vec<u64> = nums2
            .into_iter()
            .map(|num_str| num_str.trim().parse().unwrap())
            .collect();

        let op = lines[lines.len() - 1][start..end].trim();
        match op {
            "+" => {
                result1 += nums1.into_iter().fold(0, |acc, num| acc + num);
                result2 += nums2.into_iter().fold(0, |acc, num| acc + num);
            }
            "*" => {
                result1 += nums1.into_iter().fold(1, |acc, num| acc * num);
                result2 += nums2.into_iter().fold(1, |acc, num| acc * num);
            }
            _ => panic!(),
        }

        i = end + 1;
    }

    println!("Part 1: {result1}");
    println!("Part 2: {result2}");
}

fn get_col_start(nums_lines: &[String], mut i: usize, len: usize) -> usize {
    while i < len {
        if nums_lines
            .iter()
            .any(|line| i >= line.len() || line.as_bytes()[i] != b' ')
        {
            return i;
        }

        i += 1;
    }
    panic!();
}

fn get_col_end(nums_lines: &[String], mut i: usize, len: usize) -> usize {
    while i < len {
        if nums_lines
            .iter()
            .all(|line| i >= line.len() || line.as_bytes()[i] == b' ')
        {
            return i;
        }

        i += 1;
    }
    i
}
