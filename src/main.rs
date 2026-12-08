use std::fs;

use aoc2026::day8;

pub fn main() {
    let input = fs::read("input/2026/day8.txt").unwrap();
    let input = &input[..input.len() - 1];
    //     let input = b"7-8
    // 6-9,8
    // 1-4,6
    // 5-7,6,2
    // 9-2,4
    // 3-1
    // 8-3";

    // let input = fs::read_to_string("test_inputs/day1.txt").unwrap();
    let mut bb = 0;
    for _ in 0..1000000 {
        bb += std::hint::black_box(day8::part1(std::hint::black_box(input)).len());
        // bb += std::hint::black_box(day7::part1(std::hint::black_box(input)));
    }
    println!("{bb}");
}
