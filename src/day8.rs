use aoc_runner_derive::aoc;

use crate::util::fast_parse;

#[aoc(day8, part1)]
pub fn part1(input: &[u8]) -> String {
    String::from_utf8(part1_inner(input)).unwrap()
}

pub fn part1_inner(input: &[u8]) -> Vec<u8> {
    let (seed, start, length) = parse_input(input);
    day8_solve_f32(seed, start, length)
}

fn parse_input(input: &[u8]) -> (&[u8], usize, usize) {
    let mut words = input.split(|&c| (c == b' ') | (c == b'\n'));
    let seed_label = words.next().unwrap();
    debug_assert_eq!(seed_label, b"Seed:");
    let seed = words.next().unwrap();
    let start_label1 = words.next().unwrap();
    debug_assert_eq!(start_label1, b"Password");
    let start_label2 = words.next().unwrap();
    debug_assert_eq!(start_label2, b"start:");
    let start_text = words.next().unwrap();
    let (start, _) = fast_parse::<usize>(start_text);
    let length_label1 = words.next().unwrap();
    debug_assert_eq!(length_label1, b"Password");
    let length_label2 = words.next().unwrap();
    debug_assert_eq!(length_label2, b"length:");
    let length_text = words.next().unwrap();
    let (length, _) = fast_parse(length_text);
    (seed, start - 1, length)
}

#[aoc(day8, part2)]
pub fn part2(input: &[u8]) -> String {
    String::from_utf8(part2_inner(input)).unwrap()
}

pub fn part2_inner(input: &[u8]) -> Vec<u8> {
    let (seed, start, length) = parse_input(input);
    day8_solve_f64(seed, start + 100000000000000, length)
}

macro_rules! impl_day8 {
    ($f:ty) => {
        paste::paste! {
                fn [<step_back_ $f>](seed_length: $f, position: $f) -> $f {
                    let pos_after_seed = position - seed_length;
                    // quadratic formula to find largest window thats under position = the window that wrote it
                    let window_index = (((8. * pos_after_seed + 1.).sqrt() - 1.) / 2.).floor();
                    let window_start = window_index * (window_index + 1.) / 2.;
                    let window_last = window_index * 2.;
                    let offset_within_window = pos_after_seed - window_start;
                    window_last - offset_within_window
                }

        fn [<day8_solve_ $f>](seed: &[u8], start: usize, length: usize) -> Vec<u8> {
            let mut positions = (start..start + length)
                .map(|p| p as $f)
                .collect::<Vec<_>>();
            let float_length = seed.len() as $f;
            let mut changed = true;
            while changed{
                changed = false;
                for position in positions.iter_mut() {
                    if *position >= float_length {
                        changed = true;
                        *position = [<step_back_ $f>](float_length, *position);
                    }
                }
            }
            positions.into_iter().map(|p| seed[p as usize]).collect()
        }

                }
    };
}

impl_day8!(f32);
impl_day8!(f64);

#[cfg(test)]
mod tests {
    use super::*;

    const PART1_ANSWER: &[u8] = b"rdmrwmhvrwbqhvrd";
    const PART2_ANSWER: &[u8] = b"dmbqrvrdmbqhvwrd";

    #[test]
    fn test_part1_input() {
        let input = include_bytes!("../input/2026/day8.txt");
        let input = &input[..input.len() - 1];
        assert_eq!(part1_inner(input), PART1_ANSWER);
    }
    #[test]
    fn test_part2_input() {
        let input = include_bytes!("../input/2026/day8.txt");
        let input = &input[..input.len() - 1];
        assert_eq!(part2_inner(input), PART2_ANSWER);
    }

    #[test]
    fn test_part1() {
        assert_eq!(
            part1_inner(
                b"Seed: abcde
Password start: 60
Password length: 8"
            ),
            b"dceacbed"
        );
    }

    #[test]
    fn test_part2() {
        assert_eq!(
            part2_inner(
                b"Seed: abcde
Password start: 60
Password length: 8"
            ),
            b"edebcaac"
        )
    }
}
