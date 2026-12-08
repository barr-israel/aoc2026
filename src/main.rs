use std::fs;

use aoc2026::day7b;

pub fn main() {
    let input = fs::read("input/2026/day7.txt").unwrap();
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
    for _ in 0..1 {
        bb += std::hint::black_box(
            day7b::part2_inner(std::hint::black_box(input), day7b::parse_name(b"X")).0,
        );
        // bb += std::hint::black_box(day7::part1(std::hint::black_box(input)));
    }
    println!("{bb}");
}
