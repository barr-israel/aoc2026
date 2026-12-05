use std::{
    arch::x86_64::{
        __m256i, _mm256_andnot_si256, _mm256_cmpgt_epi8, _mm256_gf2p8affine_epi64_epi8,
        _mm256_loadu_si256, _mm256_set1_epi8, _mm256_set1_epi64x, _mm256_setr_epi8,
        _mm256_setzero_si256, _mm256_sub_epi8,
    },
    mem::transmute,
};

use aoc_runner_derive::aoc;

/// I told Claude to come up with a cheap function that maintains order and it bruteforce found this
/// r, o, y, g, b, v → -84, 8, 16, 104, 108, 124 as i8
const fn letter_to_order(letter: u8) -> i8 {
    (letter.wrapping_mul(52) ^ 0x84) as i8
}

const fn letter_to_key(letter: u8) -> i8 {
    ((letter == b'o') as i8)
        | (((letter == b'y') as i8) * 2)
        | (((letter == b'g') as i8) * 3)
        | (((letter == b'b') as i8) * 4)
        | (((letter == b'v') as i8) * 5)
}

#[target_feature(enable = "avx2")]
fn mask_first_n_bytes(n: u8) -> __m256i {
    // Byte indices 0 through 31
    let indices = _mm256_setr_epi8(
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24,
        25, 26, 27, 28, 29, 30, 31,
    );

    // Broadcast `n` across all 32 lanes
    let count = _mm256_set1_epi8(n as i8);

    // Signed comparison: sets lane to 0xFF where count > indices, else 0x00
    _mm256_cmpgt_epi8(count, indices)
}

const WAYPOINTS: u32 = 6;
const SIMD_WIDTH: usize = 32;
#[aoc(day2, part1, SIMD)]
pub fn part1_simd(input: &[u8]) -> u32 {
    if input.len() < SIMD_WIDTH {
        return part1(input);
    }
    unsafe { part1_simd_internal(input) }
}

#[target_feature(enable = "avx2,gfni")]
fn part1_simd_internal(input: &[u8]) -> u32 {
    let mut not_loops_sum_vector = _mm256_setzero_si256();

    // brute forced affine matrix that maps to the correct values
    let matrix = _mm256_set1_epi64x(0x040b140000000000);

    // process most of the input using SIMD in 32 byte chunks
    let mut offset = 1usize;
    while offset + SIMD_WIDTH < input.len() {
        let prev_waypoints =
            unsafe { _mm256_loadu_si256(input.as_ptr().add(offset - 1) as *const __m256i) };
        let curr_waypoints =
            unsafe { _mm256_loadu_si256(input.as_ptr().add(offset) as *const __m256i) };

        let prev_indices = _mm256_gf2p8affine_epi64_epi8::<0x06>(prev_waypoints, matrix);
        let curr_indices = _mm256_gf2p8affine_epi64_epi8::<0x06>(curr_waypoints, matrix);
        // have to count not-loops because no ge or lt on AVX2
        let not_loop = _mm256_cmpgt_epi8(curr_indices, prev_indices);
        // sub instead of add because cmpgt sets 0xff on true
        not_loops_sum_vector = _mm256_sub_epi8(not_loops_sum_vector, not_loop);
        offset += SIMD_WIDTH;
    }

    // choose and offset that doesnt UB and later ignore the parts already counted
    {
        let last_chunk_start = input.len() - SIMD_WIDTH;
        let prev_waypoints = unsafe {
            _mm256_loadu_si256(input.as_ptr().add(last_chunk_start - 1) as *const __m256i)
        };
        let curr_waypoints =
            unsafe { _mm256_loadu_si256(input.as_ptr().add(last_chunk_start) as *const __m256i) };

        let prev_indices = _mm256_gf2p8affine_epi64_epi8::<0x06>(prev_waypoints, matrix);
        let curr_indices = _mm256_gf2p8affine_epi64_epi8::<0x06>(curr_waypoints, matrix);
        // have to count not-loops because no ge or lt on AVX2
        let mut not_loop = _mm256_cmpgt_epi8(curr_indices, prev_indices);
        // ignore ones we already counted
        let mask = mask_first_n_bytes((offset - last_chunk_start) as u8);
        not_loop = _mm256_andnot_si256(mask, not_loop);
        not_loops_sum_vector = _mm256_sub_epi8(not_loops_sum_vector, not_loop);
    }

    // compute the final number of loops
    let not_loops_arr: [u8; 32] = unsafe { transmute(not_loops_sum_vector) };
    let not_loops: u32 = not_loops_arr.into_iter().map(|n| n as u32).sum();
    // handle the first input and the remainder chunk
    let first_waypoint_loops = (input[0] == b'r') as u32;
    let loops = (input.len() - 1) as u32 - not_loops + first_waypoint_loops;

    // handle the ends of the telescopic sum
    const FIRST_WAYPOINT: u32 = letter_to_key(b'r') as u32;
    let last_waypoint = letter_to_key(*input.last().unwrap());
    loops * WAYPOINTS + last_waypoint as u32 - FIRST_WAYPOINT
}

#[aoc(day2, part1)]
pub fn part1(input: &[u8]) -> u32 {
    let mut prev_waypoint = letter_to_order(b'r'); // starting from r
    let mut loops = 0u32;
    for waypoint in input
        .iter()
        // turn letter to waypoint number
        .map(|&letter_instruction| letter_to_order(letter_instruction))
    {
        if waypoint <= prev_waypoint {
            loops += 1;
        }
        prev_waypoint = waypoint;
    }
    // telescopic sum (b-a)+(c-b)...(z-y)= (z-a) plus counting the loops
    let first_waypoint = letter_to_key(b'r');
    let last_waypoint = letter_to_key(*input.last().unwrap());
    loops * WAYPOINTS + last_waypoint as u32 - first_waypoint as u32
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

    const PART1_ANSWER: u32 = 3397;
    const PART2_ANSWER: u32 = 5515;

    #[test]
    fn test_part1() {
        assert_eq!(part1("obbvb".as_bytes()), 16, "obbvb failed");
        assert_eq!(part1("roygbv".as_bytes()), 11, "roygbv failed");
        assert_eq!(part1("vbgyor".as_bytes()), 30, "vbgyor failed");
        assert_eq!(part1("vvvvvv".as_bytes()), 35, "vvvvvv failed");
    }

    #[test]
    fn test_part1_simd() {
        assert_eq!(part1_simd("obbvb".as_bytes()), 16, "obbvb failed");
        assert_eq!(part1_simd("roygbv".as_bytes()), 11, "roygbv failed");
        assert_eq!(part1_simd("vbgyor".as_bytes()), 30, "vbgyor failed");
        assert_eq!(part1_simd("vvvvvv".as_bytes()), 35, "vvvvvv failed");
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
        assert_eq!(part1(input), PART1_ANSWER);
    }

    #[test]
    fn test_part1_simd_with_file() {
        let input = include_bytes!("../input/2026/day2.txt");
        let input = &input[..input.len() - 1];
        assert_eq!(part1_simd(input), PART1_ANSWER);
    }

    #[test]
    fn test_part2_with_file() {
        let input = include_bytes!("../input/2026/day2.txt");
        let input = &input[..input.len() - 1];
        assert_eq!(part2(input), PART2_ANSWER);
    }
    #[test]
    fn test_part2_fast_with_file() {
        let input = include_bytes!("../input/2026/day2.txt");
        let input = &input[..input.len() - 1];
        assert_eq!(part2_fast(input), PART2_ANSWER);
    }
}
