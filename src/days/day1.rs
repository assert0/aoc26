use std::{collections::HashMap, fs};


pub fn day1(args: &[String]) {
    println!("Day 1");
    if args.len() != 1 {
        println!("Missing input file");
        return;
    }
    let filename = &args[0];
    println!("In file {}", filename);
    let contents = fs::read_to_string(filename).expect("Something went wrong reading the file");

    let items: Vec<i32> = contents
        .lines()
        .map(|l| l.parse::<i32>().unwrap())
        .collect();

    let mut counts = HashMap::new();
    for item in items {
        *counts.entry(item).or_insert(0) += 1;
    }
    let mut sorted: Vec<_> = counts.iter().collect();
    sorted.sort_by_key(|entry| entry.1);

    let part1: i32 = sorted[sorted.len()-3..].iter().map(|(&id, _)| id).product();
    println!("Part 1: {}", part1);

    let part2: i32 = sorted[..3].iter().map(|(&id, _)| id).product();
    println!("Part 2: {}", part2);
}
