use aoc;
use std::{collections::HashMap, hash::Hash, str::FromStr};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Coord(i64, i64, i64);

fn main() {
    let coords: Vec<Coord> = aoc::input::parse_lines_unsafe("day08").collect();

    // HashMap coord -> circuit_id (circuit_id=0 means unconnected)
    let mut circuits_id_by_coord: HashMap<Coord, i32> =
        coords.iter().map(|coord| (*coord, 0)).collect();

    // Calculate distances between pairs of boxes and sort by dist
    let mut dists = Vec::new();
    for (i, c1) in coords[..coords.len() - 1].iter().enumerate() {
        for c2 in coords[i + 1..].iter() {
            // we don't need the real distance, only to compare them for ordering.
            // that means that we don't need to do the square root
            let dist = (c2.0 - c1.0).pow(2) + (c2.1 - c1.1).pow(2) + (c2.2 - c1.2).pow(2);
            dists.push((dist, *c1, *c2));
        }
    }
    dists.sort_by_key(|d| d.0);

    let mut part1_result = None;
    let mut part2_result = None;
    let mut num_cables = 0;
    let mut num_circuits = circuits_id_by_coord.len(); // each box starts as a single-box-circuit
    let mut next_circuit_id = 1;

    for (_dist, coord1, coord2) in dists.into_iter() {
        let circuit1_id = circuits_id_by_coord[&coord1];
        let circuit2_id = circuits_id_by_coord[&coord2];

        match (circuit1_id, circuit2_id) {
            (0, 0) => {
                // none were connected: create a new circuit with them
                circuits_id_by_coord.insert(coord1, next_circuit_id);
                circuits_id_by_coord.insert(coord2, next_circuit_id);
                next_circuit_id += 1;
                num_circuits -= 1;
            }
            (0, _) => {
                // only coord2 was connected: add coord1 to coord2's circuit
                circuits_id_by_coord.insert(coord1, circuit2_id);
                num_circuits -= 1;
            }
            (_, 0) => {
                // only coord1 was connected: add coord2 to coord1's circuit
                circuits_id_by_coord.insert(coord2, circuit1_id);
                num_circuits -= 1;
            }
            _ if circuit1_id == circuit2_id => {
                // already part of the same circuit, do nothing
            }
            _ => {
                // connecting two previously different circuits: just replace all the
                // occurences of circuit2_id with circuit1_id
                for (_, circuit_id) in &mut circuits_id_by_coord {
                    if *circuit_id == circuit2_id {
                        *circuit_id = circuit1_id;
                    }
                }
                num_circuits -= 1;
            }
        }

        // part 1 finishes after making the first 1000 connections
        num_cables += 1;
        if num_cables == 1000 {
            part1_result = Some(calc_part1_result(&circuits_id_by_coord));
        }

        // part 2 finished when all the boxes (coords) are finally connected into the
        // same circuit
        if num_circuits == 1 {
            part2_result = Some(coord1.0 * coord2.0);
        }

        if part1_result.is_some() && part2_result.is_some() {
            break;
        }
    }

    println!("Part 1: {}", part1_result.unwrap());
    println!("Part 2: {}", part2_result.unwrap());
}

fn calc_part1_result(by_coord: &HashMap<Coord, i32>) -> u32 {
    let mut counts_by_circuit = HashMap::new();
    for (_, circuit) in by_coord {
        if *circuit == 0 {
            continue;
        }
        counts_by_circuit
            .entry(*circuit)
            .and_modify(|count| *count += 1u32)
            .or_insert(1);
    }

    let mut counts: Vec<u32> = counts_by_circuit.into_values().collect();
    counts.sort_by_key(|count| std::cmp::Reverse(*count));

    counts[0] * counts[1] * counts[2]
}

impl FromStr for Coord {
    type Err = aoc::input::ParseAoCInputError<Coord>;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut split = s.split(",");
        Ok(Coord(
            split.next().unwrap().parse()?,
            split.next().unwrap().parse()?,
            split.next().unwrap().parse()?,
        ))
    }
}
