use std::collections::{HashMap, HashSet};

use aoc_runner_derive::aoc;
use good_lp::{Solution, SolverModel, Variable, constraint, variable};

use crate::util::fast_parse;

#[derive(Debug, Copy, Clone)]
enum Rule {
    Between(u64, u64, u64),
    Relative(u64, u64, (i32, i32)),
}

/// convert the name into a u64 for performance and ease of use
pub fn parse_name(name_slice: &[u8]) -> u64 {
    let mut buffer = [0u8; 8];
    buffer[..name_slice.len()].copy_from_slice(name_slice);
    u64::from_ne_bytes(buffer)
}

fn parse_instructions(input: &[u8]) -> (Vec<Rule>, HashMap<u64, (i32, i32)>, HashSet<u64>) {
    let mut names = HashSet::new();
    let mut rules = Vec::new();
    let mut knowns = HashMap::new();
    for line in input.split(|&c| c == b'\n') {
        let mut parts = line.split(|&c| c == b' ');
        let name_slice = parts.next().unwrap();
        let name = parse_name(name_slice);
        names.insert(name);
        let is = parts.next().unwrap();
        debug_assert_eq!(is, b"is");
        let third = parts.next().unwrap();
        match third[0] {
            // third word is "at"
            b'a' => {
                let (x, y) = parse_at(parts);
                knowns.insert(name, (x, y));
            }
            // third word is "between"
            b'b' => {
                let (p1, p2) = parse_between(parts);
                let rule = Rule::Between(p1, name, p2);
                rules.push(rule);
                names.insert(p1);
                names.insert(p2);
            }
            // third word is "X,Y"
            _ => {
                let (other, diff) = parse_from(third, parts);
                let rule = Rule::Relative(name, other, diff);
                rules.push(rule);
                names.insert(other);
            }
        };
    }
    (rules, knowns, names)
}

fn parse_num(from: &[u8]) -> (i32, &[u8]) {
    let sign = if from[0] == b'+' { 1 } else { -1 };
    let (num, rem) = fast_parse::<i32>(&from[1..]);
    (num * sign, rem)
}

fn parse_from<'a>(third: &[u8], mut parts: impl Iterator<Item = &'a [u8]>) -> (u64, (i32, i32)) {
    let (x_diff, rem) = parse_num(third);
    let (y_diff, _) = parse_num(&rem[1..]);
    let from = parts.next().unwrap();
    debug_assert_eq!(from, b"from");
    let other_location = parts.next().unwrap();
    (parse_name(other_location), (x_diff, y_diff))
}

fn parse_between<'a>(mut parts: impl Iterator<Item = &'a [u8]>) -> (u64, u64) {
    let first = parts.next().unwrap();
    let and = parts.next().unwrap();
    debug_assert_eq!(and, b"and");
    let second = parts.next().unwrap();
    (parse_name(first), parse_name(second))
}

fn parse_at<'a>(mut parts: impl Iterator<Item = &'a [u8]>) -> (i32, i32) {
    let coord_slice = parts.next().unwrap();
    let (x, rem) = fast_parse::<i32>(coord_slice);
    let (y, _) = fast_parse::<i32>(&rem[1..]);
    (x, y)
}

// fn iterate_rules(knowns: &mut HashMap<u64, (i32, i32)>, rules: &mut Vec<Rule>) {
//     rules.retain(|rule| match rule {
//         Rule::Between(p1, p2, p3) => {
//             // we can derive the third point if we know 2 of them
//             let p1_known = knowns.get(p1);
//             let p2_known = knowns.get(p2);
//             let p3_known = knowns.get(p3);
//             match (p1_known, p2_known, p3_known) {
//                 (None, Some((x2, y2)), Some((x3, y3))) => {
//                     let x_diff = x3 - x2;
//                     let y_diff = y3 - y2;
//                     let x1 = x2 - x_diff;
//                     let y1 = y2 - y_diff;
//                     knowns.insert(*p1, (x1, y1));
//                     false
//                 }
//                 (Some((x1, y1)), None, Some((x3, y3))) => {
//                     let x2 = (x1 + x3) / 2;
//                     let y2 = (y1 + y3) / 2;
//                     knowns.insert(*p2, (x2, y2));
//                     false
//                 }
//                 (Some((x1, y1)), Some((x2, y2)), None) => {
//                     let x_diff = x1 - x2;
//                     let y_diff = y1 - y2;
//                     let x3 = x2 - x_diff;
//                     let y3 = y2 - y_diff;
//                     knowns.insert(*p3, (x3, y3));
//                     false
//                 }
//                 (Some(_), Some(_), Some(_)) => false,
//                 _ => true,
//             }
//         }
//         Rule::Relative(p1, p2, (x_diff, y_diff)) => {
//             // we can derive one if we know the other
//             let p1_known = knowns.get(p1);
//             let p2_known = knowns.get(p2);
//             match (p1_known, p2_known) {
//                 (None, None) => true,
//                 (None, Some((x2, y2))) => {
//                     let x1 = x2 + x_diff;
//                     let y1 = y2 + y_diff;
//                     knowns.insert(*p1, (x1, y1));
//                     false
//                 }
//                 (Some((x1, y1)), None) => {
//                     let x2 = x1 - x_diff;
//                     let y2 = y1 - y_diff;
//                     knowns.insert(*p2, (x2, y2));
//                     false
//                 }
//                 (Some(_), Some(_)) => false,
//             }
//         }
//     });
// }

fn lp_solve(
    rules: Vec<Rule>,
    knowns: HashMap<u64, (i32, i32)>,
    names: HashSet<u64>,
    target: u64,
) -> (i32, i32) {
    let mut variables = good_lp::variables! {};
    let mut variables_map = HashMap::<u64, (Variable, Variable)>::new();
    for name in names {
        let x_var = variables.add(variable());
        let y_var = variables.add(variable());
        variables_map.insert(name, (x_var, y_var));
    }

    let mut problem = variables.minimise(0).using(good_lp::default_solver);
    for (name, (x, y)) in knowns {
        let (x_var, y_var) = *variables_map.get(&name).unwrap();
        problem = problem.with(constraint!(x_var == x));
        problem = problem.with(constraint!(y_var == y));
    }

    for rule in rules {
        match rule {
            Rule::Between(p1, p2, p3) => {
                let p1_var = *variables_map.get(&p1).unwrap();
                let p2_var = *variables_map.get(&p2).unwrap();
                let p3_var = *variables_map.get(&p3).unwrap();
                problem = problem.with(constraint!(2 * p2_var.0 == (p1_var.0 + p3_var.0)));
                problem = problem.with(constraint!(2 * p2_var.1 == (p1_var.1 + p3_var.1)));
            }
            Rule::Relative(p1, p2, diff) => {
                let p1_var = *variables_map.get(&p1).unwrap();
                let p2_var = *variables_map.get(&p2).unwrap();
                problem = problem.with(constraint!(p1_var.0 == p2_var.0 + diff.0));
                problem = problem.with(constraint!(p1_var.1 == p2_var.1 + diff.1));
            }
        }
    }
    let solution = problem.solve().unwrap();
    let target_variable = *variables_map.get(&target).unwrap();
    let x = solution.value(target_variable.0);
    let y = solution.value(target_variable.1);
    (x as i32, y as i32)
}

#[aoc(day7, part2)]
pub fn part2(input: &[u8]) -> String {
    let (x, y) = part2_inner(input, parse_name(b"X"));
    format!("{x},{y}")
}

pub fn part2_inner(input: &[u8], target: u64) -> (i32, i32) {
    let (rules, knowns, names) = parse_instructions(input);
    lp_solve(rules, knowns, names, target)
    // for _ in 0.. {
    //     if let Some(p) = knowns.get(&target) {
    //         return *p;
    //     }
    //     let prev_len = knowns.len();
    //     iterate_rules(&mut knowns, &mut rules);
    //     if knowns.len() == prev_len {
    //         // simple iteration stuck, use LP
    //         break;
    //     }
    // }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PART2_ANSWER: (i32, i32) = (13744, 12365);

    #[test]
    fn test_part2() {
        assert_eq!(
            part2_inner(
                b"A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B",
                parse_name(b"SHOVEL")
            ),
            (10185, 13797)
        );
    }
    #[test]
    fn test_part2_input() {
        let input = include_bytes!("../input/2026/day7.txt");
        let input = &input[..input.len() - 1];
        assert_eq!(part2_inner(input, parse_name(b"X")), PART2_ANSWER);
    }
}
