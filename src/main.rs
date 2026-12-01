use std::fs;

use aoc2026::day1;

pub fn main() {
    let input = fs::read_to_string("input/2026/day1.txt").unwrap();
    // let input = fs::read_to_string("test_inputs/day1.txt").unwrap();
    let mut bb = 0;
    for _ in 0..1000000 {
        bb += std::hint::black_box(day1::part1(std::hint::black_box(input.as_bytes())));
    }
    println!("{bb}");
}
