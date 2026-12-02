use aoc_runner_derive::aoc;

const fn letter_to_key(letter: u8) -> u8 {
    ((letter == b'o') as u8)
        | (((letter == b'y') as u8) * 2)
        | (((letter == b'g') as u8) * 3)
        | (((letter == b'b') as u8) * 4)
        | (((letter == b'v') as u8) * 5)
}

#[aoc(day2, part1)]
pub fn part1(input: &[u8]) -> u32 {
    const WAYPOINTS: i8 = 6;
    input
        .iter()
        // turn letter to waypoint number
        .map(|&letter_instruction| letter_to_key(letter_instruction))
        .fold(
            (0u32, 0u8),
            |(traveled, current_waypoint), next_waypoint| {
                let mut to_travel = next_waypoint as i8 - current_waypoint as i8;
                if to_travel <= 0 {
                    to_travel += WAYPOINTS;
                }
                (traveled + to_travel as u32, next_waypoint)
            },
        )
        .0
}

#[aoc(day2, part2, Fast)]
pub fn part2_fast(input: &[u8]) -> u32 {
    const WAYPOINTS: u32 = 6;
    (input.len() as u32 - 1) * WAYPOINTS + 1
}

#[aoc(day2, part2, Regular)]
pub fn part2(input: &[u8]) -> u32 {
    const WAYPOINTS: u32 = 6;
    static WAYPOINT_INDEX: [i8; 256] = {
        let mut waypoint_index = [0i8; 256];
        waypoint_index['r' as usize] = 6;
        waypoint_index['o' as usize] = 1;
        waypoint_index['y' as usize] = 2;
        waypoint_index['g' as usize] = 3;
        waypoint_index['b' as usize] = 4;
        waypoint_index['v' as usize] = 5;
        waypoint_index
    };
    let total_waypoints = input.len() as u32;
    let mut min_found = 6i8;
    for &waypoint in input.iter() {
        let waypoint = waypoint as usize;
        let index = WAYPOINT_INDEX[waypoint];
        if min_found > index {
            min_found = index;
        }
        if min_found == 1 {
            break;
        }
    }
    // max_found as u32 + // first movement from r to the first rearragend waypoint
    // (total_waypoints - 1 ) * waypoints // pretent each movement is maximal
    //     - (max_found - min_found) as u32 // deduct the cases its not
    // equivelant to above
    (total_waypoints - 1) * WAYPOINTS + min_found as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        assert_eq!(part1("obbvb".as_bytes()), 16, "obbvb failed");
        assert_eq!(part1("roygbv".as_bytes()), 11, "roygbv failed");
        assert_eq!(part1("vbgyor".as_bytes()), 30, "vbgyor failed");
        assert_eq!(part1("vvvvvv".as_bytes()), 35, "vvvvvv failed");
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2("rybryb".as_bytes()), 32, "rybryb failed");
        assert_eq!(part2("vrvbvg".as_bytes()), 33, "vrvbvg failed");
        assert_eq!(part2("groovyyoyo".as_bytes()), 55, "groovyyoyo failed");
        assert_eq!(
            part2("roygbvroygbvroygbv".as_bytes()),
            103,
            "roygbvroygbvroygbv failed"
        );
    }

    #[test]
    fn test_part1_with_file() {
        let input = include_bytes!("../input/2026/day2.txt");
        let input = &input[..input.len() - 1];
        assert_eq!(part1(input), 3397);
    }
    #[test]
    fn test_part2_with_file() {
        let input = include_bytes!("../input/2026/day2.txt");
        let input = &input[..input.len() - 1];
        assert_eq!(part2(input), 5515);
    }
    #[test]
    fn test_part2_fast_with_file() {
        let input = include_bytes!("../input/2026/day2.txt");
        let input = &input[..input.len() - 1];
        assert_eq!(part2_fast(input), 5515);
    }
}
