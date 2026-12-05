use aoc_runner_derive::aoc;

fn tree(input: &[u8], y: usize, x: usize, width: usize) -> bool {
    input[y * (width + 1) + x] == b'#'
}

#[aoc(day3, part1)]
pub fn part1(input: &[u8]) -> u32 {
    let width = input.iter().position(|&c| c == b'\n').unwrap();
    let height = (input.len() + 1) / (width + 1);
    let mut count = 0u32;
    let mut tree_positions = Vec::new();
    for y in 0..height {
        for x in 0..width {
            if tree(input, y, x, width) {
                tree_positions.push((y, x));
            }
        }
    }
    for (tree_idx, &tree1) in tree_positions.iter().enumerate() {
        for &tree2 in &tree_positions[tree_idx + 1..] {
            if tree2.0 != tree1.0 {
                // we are in the next row, stop checking
                break;
            }
            let row = tree1.0;
            let side_size = tree2.1 - tree1.1;
            let bottom_row = row + side_size;
            if bottom_row >= height {
                // this side length is too long, and any other tree in this wrong will make it even
                // longer
                break;
            }
            if tree(input, bottom_row, tree1.1, width) & tree(input, bottom_row, tree2.1, width) {
                count += 1;
            }
        }
    }
    count
}
#[aoc(day3, part1, Naive)]
pub fn part1_naive(input: &[u8]) -> u32 {
    let width = input.iter().position(|&c| c == b'\n').unwrap();
    let height = (input.len() + 1) / (width + 1);
    let mut count = 0u32;
    for y in 0..height {
        for x in 0..width {
            if !tree(input, y, x, width) {
                continue;
            }
            let max_side = (width - x).min(height - y);
            for side_size in 1..max_side {
                if check_square(input, y, x, side_size, width) {
                    count += 1;
                }
            }
        }
    }
    count
}

fn check_square(input: &[u8], y: usize, x: usize, side_size: usize, width: usize) -> bool {
    tree(input, y + side_size, x, width)
        & tree(input, y, x + side_size, width)
        & tree(input, y + side_size, x + side_size, width)
}

#[aoc(day3, part2, New)]
pub fn part2(input: &[u8]) -> u32 {
    // println!("{}", std::str::from_utf8(input).unwrap());
    let width = input.iter().position(|&c| c == b'\n').unwrap();
    let height = (input.len() + 1) / (width + 1);
    let mut count = 0u32;
    let mut tree_positions = Vec::new();
    for y in 0..height {
        for x in 0..width {
            if tree(input, y, x, width) {
                tree_positions.push((y, x));
            }
        }
    }
    for (tree_idx, &tree1) in tree_positions.iter().enumerate() {
        for &tree2 in &tree_positions[tree_idx + 1..] {
            if tree2.1 <= tree1.1 {
                // we are only looking for the top side of the square right now
                continue;
            }
            let y = tree1.0;
            let x = tree1.1;
            let side_size = tree2.1 - tree1.1;
            let skew = tree2.0 - tree1.0;
            if (y + side_size + skew >= height) | (skew > x) {
                // doesn't fit in the grid
                continue;
            }
            if tree(input, y + side_size, x - skew, width)
                & tree(input, y + side_size + skew, x + side_size - skew, width)
            {
                // println!("square at {tree1:?},{tree2:?},{side_size},{skew}");
                count += 1;
            }
        }
    }
    count
}

#[aoc(day3, part2, Naive)]
pub fn part2_old(input: &[u8]) -> u32 {
    // println!("{}", std::str::from_utf8(input).unwrap());
    let width = input.iter().position(|&c| c == b'\n').unwrap();
    let height = (input.len() + 1) / (width + 1);
    let mut count = 0u32;
    // println!("{height}x{width}");
    for y in 0..height {
        for x in 0..width {
            if !tree(input, y, x, width) {
                continue;
            }
            // the other corners cant be outside the grid
            let max_side = (width - x).min(height - y);
            for side_size in 1..max_side {
                // skew might put bottom left corner and bottom right corner outside the grid
                let max_skew = x.min(height - (y + side_size + 1));
                for skew in 0..(max_skew + 1) {
                    // println!("testing {y},{x},{side_size},{max_skew},{skew}");
                    if check_skew_square(input, y, x, side_size, skew, width) {
                        // println!("square at {y},{x},{side_size},{skew}");
                        count += 1;
                    }
                }
            }
        }
    }
    count
}

fn check_skew_square(
    input: &[u8],
    y: usize,
    x: usize,
    side_size: usize,
    skew: usize,
    width: usize,
) -> bool {
    tree(input, y + side_size, x - skew, width)
        & tree(input, y + skew, x + side_size, width)
        & tree(input, y + side_size + skew, x + side_size - skew, width)
}

#[cfg(test)]
mod tests {
    use super::*;

    const PART1_ANSWER: u32 = 298;
    const PART2_ANSWER: u32 = 1119;

    #[test]
    fn test_part1() {
        assert_eq!(
            part1(
                b".#..#
.....
.....
.#..#
....."
            ),
            1,
            "input 1 failed"
        );
        assert_eq!(
            part1(
                b"#.###
.##.#
##.##
.#.#.
.##.#"
            ),
            1,
            "input 2 failed"
        );
        assert_eq!(
            part1(
                b"#..#
.##.
.##.
#..#"
            ),
            2,
            "input 3 failed"
        );
        assert_eq!(
            part1(
                b"#...#
.....
..#.#
.....
#.#.#"
            ),
            2,
            "input 4 failed"
        );
        assert_eq!(
            part1(
                b"#.#.#
.....
#.#.#
.....
#.#.#"
            ),
            5,
            "input 5 failed"
        );
        assert_eq!(
            part1(
                b"#####
#####
#####
#####
#####"
            ),
            30,
            "input 6 failed"
        );
    }
    #[test]
    fn test_part2() {
        assert_eq!(
            part2(
                b".#..#
.....
.....
.#..#
....."
            ),
            1,
            "input 1 failed"
        );
        assert_eq!(
            part2(
                b".#...
....#
.....
#....
...#."
            ),
            1,
            "input 2 failed"
        );
        assert_eq!(
            part2(
                b"....#..
.......
#......
.......
......#
.......
..#...."
            ),
            1,
            "input 3 failed"
        );
        assert_eq!(
            part2(
                b"#..#..#
.......
.......
#..#..#
.......
.......
#..#..#"
            ),
            6,
            "input 4 failed"
        );
        assert_eq!(
            part2(
                b"..#....
....#..
.#....#
...#...
#....#.
..#....
....#.."
            ),
            6,
            "input 5 failed"
        );
        assert_eq!(
            part2(
                b"#.###
.##.#
##.##
.#.#.
.##.#"
            ),
            5,
            "input 6 failed"
        );
        assert_eq!(
            part2(
                b"#######
#######
#######
#######
#######
#######
#######"
            ),
            196,
            "input 7 failed"
        );
    }

    #[test]
    fn test_part1_with_file() {
        let input = include_bytes!("../input/2026/day3.txt");
        let input = &input[..input.len() - 1];
        assert_eq!(part1(input), PART1_ANSWER);
    }

    #[test]
    fn test_part1_naive_with_file() {
        let input = include_bytes!("../input/2026/day3.txt");
        let input = &input[..input.len() - 1];
        assert_eq!(part1_naive(input), PART1_ANSWER);
    }

    #[test]
    fn test_part2_with_file() {
        let input = include_bytes!("../input/2026/day3.txt");
        let input = &input[..input.len() - 1];
        assert_eq!(part2(input), PART2_ANSWER);
    }

    #[test]
    fn test_part2_old_with_file() {
        let input = include_bytes!("../input/2026/day3.txt");
        let input = &input[..input.len() - 1];
        assert_eq!(part2_old(input), PART2_ANSWER);
    }
}
