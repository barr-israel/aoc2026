use std::fs;

use aoc2026::day3;

pub fn main() {
    let input = fs::read("input/2026/day3.txt").unwrap();
    let input = &input[..input.len() - 1];
    // let input = fs::read_to_string("test_inputs/day1.txt").unwrap();
    let mut bb = 0;
    for _ in 0..1000 {
        bb += std::hint::black_box(day3::part2(std::hint::black_box(input)));
    }
    println!("{bb}");
}
