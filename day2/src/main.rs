use std::{collections::HashMap, fs};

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
    let mut program: Vec<char> = fs::read_to_string("input.txt")
        .expect("Unable to read the file!")
        .chars()
        .collect();

    println!("Part 1: {}", run_program(&program));

    maximise_program(&mut program);

    println!("Part 2: {}", run_program(&program))
}

fn run_program(program: &[char]) -> u32 {
    program
        .iter()
        .fold((0, 0), |(distance_jumped, current_position), jump| {
            let to = parse_jump(*jump);
            (
                distance_jumped + distance(current_position, to),
                to,
            )
        })
        .0
}

fn maximise_program(chars: &mut [char]) {
    let priority = ['r', 'v', 'b', 'g', 'y', 'o'];
    let ranks: HashMap<char, usize> = priority
        .iter()
        .enumerate()
        .map(|(rank, &ch)| (ch, rank))
        .collect();

    chars.sort_by_cached_key(|&ch| ranks.get(&ch).copied().expect("Invalid char!"));
}
