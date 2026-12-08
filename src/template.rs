use aoc_runner_derive::aoc;

#[aoc(day1, part1)]
pub fn part1(input: &[u8]) -> u32 {
    todo!()
}

#[aoc(day1, part2)]
pub fn part2(input: &[u8]) -> u32 {
    todo!()
}
#[cfg(test)]
mod tests {
    use super::*;

    const PART1_ANSWER: u32 = 0;
    const PART2_ANSWER: u32 = 0;

    #[test]
    fn test_part1_input() {
        let input = include_bytes!("../input/2026/day1.txt");
        let input = &input[..input.len() - 1];
        assert_eq!(part1(input), PART1_ANSWER);
    }
    #[test]
    fn test_part2_input() {
        let input = include_bytes!("../input/2026/day1.txt");
        let input = &input[..input.len() - 1];
        assert_eq!(part2(input), PART2_ANSWER);
    }

    #[test]
    fn test_part1() {
        assert_eq!(part1(b""), 0);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(b""), 0)
    }
}
