use std::{collections::HashMap, fs};

fn main() {
    let lines = fs::read_to_string("input.txt").expect("Unable to read the file!");
    let lines = lines.split("\n");

    let mut map: HashMap<i32, i32> = HashMap::new();

    lines.into_iter().for_each(|item| {
        let num = item.parse::<i32>().expect("Unable to parse number");
        *map.entry(num).or_insert(0) += 1;
    });

    let mut vec: Vec<(i32, i32)> = map.into_iter().collect();

    vec.sort_by_key(|(_, b)| *b);
    
    println!("{}", multiply3(&vec));

    vec.reverse();

    println!("{}", multiply3(&vec));
}

fn multiply3(vec: &[(i32, i32)]) -> i32 {
    vec
        .iter()
        .rev()
        .take(3)
        .fold(1, |acc, &(val, _)| acc * val)
}
