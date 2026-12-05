use std::arch::x86_64::_pext_u32;

use aoc_runner_derive::aoc;

#[aoc(day1, part1)]
pub fn part1(input: &[u8]) -> u32 {
    const LINE_LEN: usize = 4usize;
    let mut id_hist = vec![0u32; 1 << 12];
    let mut pos = 0usize;
    while pos < input.len() {
        // convert the line to a u32 so we can extract bits
        let line_as_num = unsafe { (input.as_ptr().add(pos) as *const u32).read_unaligned() };
        // extract the relevant 12 bits that represent the number
        let id_key = unsafe { _pext_u32(line_as_num, 0x000f0f0f) };
        unsafe { *id_hist.get_unchecked_mut(id_key as usize) += 1 };
        // unsafe { (*id_hist.get_unchecked_mut(id as usize)) += 1 };
        pos += LINE_LEN;
    }
    let mut max1 = 0u32;
    let mut max1_count = 0u32;
    let mut max2 = 0u32;
    let mut max2_count = 0u32;
    let mut max3 = 0u32;
    let mut max3_count = 0u32;
    for hundreds in 1..10u32 {
        let key1 = hundreds;
        for tens in 0..10u32 {
            let key2 = key1 | tens << 4;
            for ones in 0..10u32 {
                let key3 = key2 | ones << 8;
                let count = id_hist[key3 as usize];
                let id = hundreds * 100 + tens * 10 + ones;
                if count == 0 {
                    continue;
                }
                if count < max3_count {
                    continue;
                }
                if count < max2_count {
                    // new 3rd best
                    max3 = id;
                    max3_count = count;
                    continue;
                } else {
                    // at least new 2nd best
                    max3 = max2;
                    max3_count = max2_count;
                }
                if count < max1_count {
                    // new 2nd best
                    max2 = id;
                    max2_count = count;
                    continue;
                } else {
                    // new best
                    max2 = max1;
                    max2_count = max1_count;
                    max1 = id;
                    max1_count = count;
                }
            }
        }
    }
    max1 * max2 * max3
}

#[aoc(day1, part2)]
pub fn part2(input: &[u8]) -> u32 {
    const LINE_LEN: usize = 4usize;
    let mut id_hist = vec![0u32; 1 << 12];
    let mut pos = 0usize;
    while pos < input.len() {
        // convert the line to a u32 so we can extract bits
        let line_as_num = unsafe { (input.as_ptr().add(pos) as *const u32).read_unaligned() };
        // extract the relevant 12 bits that represent the number
        let id_key = unsafe { _pext_u32(line_as_num, 0x000f0f0f) };
        unsafe { *id_hist.get_unchecked_mut(id_key as usize) += 1 };
        // unsafe { (*id_hist.get_unchecked_mut(id as usize)) += 1 };
        pos += LINE_LEN;
    }
    let mut min1 = 0u32;
    let mut min1_count = 10000u32;
    let mut min2 = 0u32;
    let mut min2_count = 10000u32;
    let mut min3 = 0u32;
    let mut min3_count = 10000u32;
    for hundreds in 1..10u32 {
        let key1 = hundreds;
        for tens in 0..10u32 {
            let key2 = key1 | tens << 4;
            for ones in 0..10u32 {
                let key3 = key2 | ones << 8;
                let count = id_hist[key3 as usize];
                if count == 0 {
                    continue;
                }
                let id = hundreds * 100 + tens * 10 + ones;
                if count > min3_count {
                    continue;
                }
                if count > min2_count {
                    // new 3rd best
                    min3 = id;
                    min3_count = count;
                    continue;
                } else {
                    // at least new 2nd best
                    min3 = min2;
                    min3_count = min2_count;
                }
                if count > min1_count {
                    // new 2nd best
                    min2 = id;
                    min2_count = count;
                    continue;
                } else {
                    // new best
                    min2 = min1;
                    min2_count = min1_count;
                    min1 = id;
                    min1_count = count;
                }
            }
        }
    }
    min1 * min2 * min3
}
#[cfg(test)]
mod tests {
    use super::*;

    const PART1_ANSWER: u32 = 112105312;
    const PART2_ANSWER: u32 = 142554384;

    #[test]
    fn test_part1_with_file() {
        let input = include_bytes!("../input/2026/day1.txt");
        let input = &input[..input.len() - 1];
        assert_eq!(part1(input), PART1_ANSWER);
    }
    #[test]
    fn test_part2_with_file() {
        let input = include_bytes!("../input/2026/day1.txt");
        let input = &input[..input.len() - 1];
        assert_eq!(part2(input), PART2_ANSWER);
    }
}
