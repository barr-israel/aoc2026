use std::{collections::HashMap, io::Write};

use aoc_runner_derive::aoc;

use crate::util::fast_parse;

#[derive(Debug, Copy, Clone)]
enum Instruction {
    Position(i32, i32),
    Between(u64, u64),
    Relative(u64, (i32, i32)),
}

/// convert the name into a u64 for performance and ease of use
fn parse_name(name_slice: &[u8]) -> u64 {
    let mut buffer = [0u8; 8];
    buffer[..name_slice.len()].copy_from_slice(name_slice);
    u64::from_ne_bytes(buffer)
}

fn parse_instructions(input: &[u8]) -> HashMap<u64, Instruction> {
    let mut instructions = HashMap::new();
    for line in input.split(|&c| c == b'\n') {
        let mut parts = line.split(|&c| c == b' ');
        let name_slice = parts.next().unwrap();
        let is = parts.next().unwrap();
        debug_assert_eq!(is, b"is");
        let third = parts.next().unwrap();
        let instruction = match third[0] {
            // third word is "at"
            b'a' => parse_at(parts),
            // third word is "between"
            b'b' => parse_between(parts),
            // third word is "X,Y"
            _ => parse_from(third, parts),
        };
        instructions.insert(parse_name(name_slice), instruction);
    }
    instructions
}

fn parse_num(from: &[u8]) -> (i32, &[u8]) {
    let sign = if from[0] == b'+' { 1 } else { -1 };
    let (num, rem) = fast_parse::<i32>(&from[1..]);
    (num * sign, rem)
}

fn parse_from<'a>(third: &[u8], mut parts: impl Iterator<Item = &'a [u8]>) -> Instruction {
    let (x_diff, rem) = parse_num(third);
    let (y_diff, _) = parse_num(&rem[1..]);
    let from = parts.next().unwrap();
    debug_assert_eq!(from, b"from");
    let other_location = parts.next().unwrap();
    Instruction::Relative(parse_name(other_location), (x_diff, y_diff))
}

fn parse_between<'a>(mut parts: impl Iterator<Item = &'a [u8]>) -> Instruction {
    let first = parts.next().unwrap();
    let and = parts.next().unwrap();
    debug_assert_eq!(and, b"and");
    let second = parts.next().unwrap();
    Instruction::Between(parse_name(first), parse_name(second))
}

fn parse_at<'a>(mut parts: impl Iterator<Item = &'a [u8]>) -> Instruction {
    let coord_slice = parts.next().unwrap();
    let (x, rem) = fast_parse::<i32>(coord_slice);
    let (y, _) = fast_parse::<i32>(&rem[1..]);
    Instruction::Position(x, y)
}

fn compute_absolute_position(
    instructions: &mut HashMap<u64, Instruction>,
    name: u64,
) -> (i32, i32) {
    let instruction = *instructions.get(&name).unwrap();
    match instruction {
        Instruction::Position(x, y) => (x, y),
        Instruction::Between(a, b) => {
            let a_pos = compute_absolute_position(instructions, a);
            let b_pos = compute_absolute_position(instructions, b);
            let x = (a_pos.0 + b_pos.0) / 2;
            let y = (a_pos.1 + b_pos.1) / 2;
            instructions.insert(name, Instruction::Position(x, y));
            (x, y)
        }
        Instruction::Relative(from, (x_diff, y_diff)) => {
            let from_pos = compute_absolute_position(instructions, from);
            let x = from_pos.0 + x_diff;
            let y = from_pos.1 + y_diff;
            instructions.insert(name, Instruction::Position(x, y));
            (x, y)
        }
    }
}

#[aoc(day7, part1)]
pub fn part1(input: &[u8]) -> String {
    let (x, y) = part1_inner(input);
    format!("{x},{y}")
}

pub fn part1_inner(input: &[u8]) -> (i32, i32) {
    let mut instructions = parse_instructions(input);
    // println!("{instructions:?}");
    let shovel_pos = compute_absolute_position(&mut instructions, parse_name(b"SHOVEL"));
    // println!("{instructions:?}");
    // println!("{shovel_pos:?}");
    shovel_pos
}

fn print_map(mut instructions: HashMap<u64, Instruction>) {
    let names: Vec<u64> = instructions.keys().copied().collect();
    let mut map = vec![vec![b' '; 20000]; 20000];
    for name in names {
        println!("computing {name}");
        let (x, y) = compute_absolute_position(&mut instructions, name);
        map[y as usize][x as usize] = b'X';
    }
    let mut stdout = std::io::stdout().lock();
    for row in map {
        stdout.write_all(&row).unwrap();
        stdout.write_all(b"\n").unwrap();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PART1_ANSWER: (i32, i32) = (17140, 14715);

    #[test]
    fn test_part1() {
        assert_eq!(
            part1_inner(
                b"A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B"
            ),
            (10185, 13797)
        );
    }

    #[test]
    fn test_part1_input() {
        let input = include_bytes!("../input/2026/day7.txt");
        let input = &input[..input.len() - 1];
        assert_eq!(part1_inner(input), PART1_ANSWER);
    }
}
