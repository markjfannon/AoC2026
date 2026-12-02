use std::{cmp::Reverse, fs};

fn parse_jump(char: char) -> u32 {
    match char {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("Incompatible character"),
    }
}

fn distance(from: u32, to: u32) -> u32 {
    1 + (5 + to - from) % 6
}

fn main() {
    let mut program: Vec<u32> = fs::read_to_string("input.txt")
        .expect("Unable to read the file!")
        .chars()
        .map(parse_jump)
        .collect();

    println!("Part 1: {}", run_program(&program));

    program.sort_unstable_by_key(|mv| Reverse(distance(0, *mv)));

    println!("Part 2: {}", run_program(&program))
}

fn run_program(program: &[u32]) -> u32 {
    program
        .iter()
        .fold((0, 0), |(distance_jumped, current_position), jump| {
            let to = *jump;
            (distance_jumped + distance(current_position, to), to)
        })
        .0
}
