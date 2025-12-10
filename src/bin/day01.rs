use aoc;

fn main() {
    let movs = aoc::input::read_lines("day01").map(|rot| {
        let abs = &rot[1..]
            .parse::<i32>()
            .expect(&format!("Invalid rotation amount {}", &rot[1..]));
        match &rot[..1] {
            "R" => *abs,
            "L" => -*abs,
            d => panic!("Unexpected direction {d}"),
        }
    });

    let mut pos = 50;
    let mut pwd1 = 0;
    let mut pwd2 = 0;

    for mut mov in movs {
        if mov >= 100 {
            pwd2 += mov / 100;
            mov = mov % 100;
        } else if mov <= -100 {
            pwd2 += -mov / 100;
            mov = mov % 100;
        }

        let pos_was_0 = pos == 0;
        pos += mov;

        if pos > 99 {
            pos -= 100;
            if pos != 0 {
                pwd2 += 1;
            }
        } else if pos < 0 {
            pos += 100;
            if !pos_was_0 {
                pwd2 += 1;
            }
        }

        if pos == 0 {
            pwd1 += 1;
            pwd2 += 1;
        }
    }

    println!("Part 1: password = {pwd1}");
    println!("Part 2: password = {pwd2}");
}
