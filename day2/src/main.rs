use std::{collections::HashMap, fs};

const DISTANCES: [[u32; 6]; 6] = [
    [6, 1, 2, 3, 4, 5],
    [5, 6, 1, 2, 3, 4],
    [4, 5, 6, 1, 2, 3],
    [3, 4, 5, 6, 1, 2],
    [2, 3, 4, 5, 6, 1],
    [1, 2, 3, 4, 5, 6],
];

fn parse_jump(char: char) -> usize {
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

fn main() {
    let program = fs::read_to_string("input.txt").expect("Unable to read the file!");
    let mut progchars: Vec<char> = program.chars().collect();

    println!("Part 1: {}", run_program(&progchars));

    maximise_program(&mut progchars);

    println!("Part 2: {}", run_program(&progchars))
}

fn run_program(program: &[char]) -> u32 {
     let (distance, _) =
        program
            .iter()
            .fold((0, 0), |(distance_jumped, current_position), jump| {
                (
                    distance_jumped + DISTANCES[current_position][parse_jump(*jump)],
                    parse_jump(*jump),
                )
            });
    
    distance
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
