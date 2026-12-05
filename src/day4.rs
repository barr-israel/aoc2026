use aoc_runner_derive::aoc;

#[aoc(day4, part1, OneHotTransposed)]
pub fn part1_onehot_transposed(input: &[u8]) -> u32 {
    let mut one_hot_converted = vec![];
    input
        .split(|&c| c == b'\n')
        .map(|barcode| {
            one_hot_converted.clear();
            one_hot_converted.extend(barcode.iter().map(|&b| ONE_HOT_TABLE[b as usize]));
            handle_barcode_onehot_transposed(&one_hot_converted)
        })
        .sum()
}
#[aoc(day4, part1, OneHot)]
pub fn part1_onehot(input: &[u8]) -> u32 {
    let mut one_hot_converted = vec![];
    let mut buffer = vec![];
    input
        .split(|&c| c == b'\n')
        .map(|barcode| {
            one_hot_converted.clear();
            one_hot_converted.extend(barcode.iter().map(|&b| ONE_HOT_TABLE[b as usize]));
            handle_barcode_onehot(&one_hot_converted, &mut buffer)
        })
        .sum()
}

#[aoc(day4, part1)]
pub fn part1(input: &[u8]) -> u32 {
    let mut buffer = vec![];
    input
        .split(|&c| c == b'\n')
        .map(|barcode| handle_barcode(barcode, &mut buffer))
        .sum()
}

static ONE_HOT_TABLE: [u8; 256] = {
    let mut one_hot_table = [0u8; 256];
    one_hot_table[b'r' as usize] = 0b0000001;
    one_hot_table[b'o' as usize] = 0b0000010;
    one_hot_table[b'y' as usize] = 0b0000100;
    one_hot_table[b'g' as usize] = 0b0001000;
    one_hot_table[b'b' as usize] = 0b0010000;
    one_hot_table[b'v' as usize] = 0b0100000;
    one_hot_table[b'?' as usize] = 0b0111111;
    one_hot_table
};

#[aoc(day4, part2, OneHotTransposed)]
pub fn part2_onehot_transposed(input: &[u8]) -> u32 {
    let mut converted_input = vec![0u8; input.len()];
    let mut filled_bytes = 0usize;
    for &byte in input {
        let one_hot_byte = ONE_HOT_TABLE[byte as usize];
        converted_input[filled_bytes] = one_hot_byte;
        filled_bytes += (one_hot_byte != 0) as usize;
    }
    converted_input.truncate(filled_bytes);
    handle_barcode_onehot_transposed(&converted_input)
}

#[aoc(day4, part2, OneHot)]
pub fn part2_onehot(input: &[u8]) -> u32 {
    let mut converted_input = vec![0u8; input.len()];
    let mut filled_bytes = 0usize;
    for &byte in input {
        let one_hot_byte = ONE_HOT_TABLE[byte as usize];
        converted_input[filled_bytes] = one_hot_byte;
        filled_bytes += (one_hot_byte != 0) as usize;
    }
    converted_input.truncate(filled_bytes);
    let mut buffer = vec![];
    handle_barcode_onehot(&converted_input, &mut buffer)
}

#[aoc(day4, part2)]
pub fn part2(input: &[u8]) -> u32 {
    let input: Vec<u8> = input.iter().filter(|&&c| c != b'\n').cloned().collect();
    let mut buffer = vec![];
    input
        .split(|&c| c == b'\n')
        .map(|barcode| handle_barcode(barcode, &mut buffer))
        .sum()
}

fn handle_barcode_onehot_transposed(barcode: &[u8]) -> u32 {
    // check lengths until minimum allowed is found
    'length_loop: for possible_length in 1..barcode.len() {
        for index in 0..possible_length {
            let mut value = barcode[index];
            // iterate over every other index that must match this one for the current length to pass
            for other_index in (index..barcode.len()).step_by(possible_length) {
                value &= barcode[other_index];
                if value == 0 {
                    // mismatch bail this length
                    continue 'length_loop;
                }
            }
        }
        // all indices passed, length is valid
        return possible_length as u32;
    }
    // all lengths failed, must use the whole barcode
    barcode.len() as u32
}
fn handle_barcode_onehot(barcode: &[u8], prefix_buf: &mut Vec<u8>) -> u32 {
    'length_loop: for possible_length in 1..barcode.len() {
        prefix_buf.clear();
        prefix_buf.extend_from_slice(&barcode[..possible_length]);
        // check every repeat of the prefix is valid
        for offset in (possible_length..barcode.len()).step_by(possible_length) {
            let length_to_compare = (barcode.len() - offset).min(possible_length);
            // compare byte by byte, taking wildcards into account
            let window_to_compare = &barcode[offset..offset + length_to_compare];
            for (prefix_byte, window_byte) in prefix_buf.iter_mut().zip(window_to_compare.iter()) {
                *prefix_byte &= window_byte;
                if *prefix_byte == 0 {
                    continue 'length_loop;
                }
            }
        }
        // all repeat matched, minimum found
        // println!("{possible_length} found for {}", u8str(barcode));
        return possible_length as u32;
    }
    // all shorter lengths tested, must use the entire barcode
    barcode.len() as u32
}

fn handle_barcode(barcode: &[u8], prefix_buf: &mut Vec<u8>) -> u32 {
    const WILDCARD: u8 = b'?';
    // check lengths until minimum allowed is found
    'length_loop: for possible_length in 1..barcode.len() {
        prefix_buf.clear();
        prefix_buf.extend_from_slice(&barcode[..possible_length]);
        // check every repeat of the prefix is valid
        for offset in (possible_length..barcode.len()).step_by(possible_length) {
            let length_to_compare = (barcode.len() - offset).min(possible_length);
            // println!(
            //     "comparing {} and {}",
            //     u8str(&prefix_buf[..length_to_compare]),
            //     u8str(&barcode[offset..offset + length_to_compare])
            // );
            // compare byte by byte, taking wildcards into account
            let window_to_compare = &barcode[offset..offset + length_to_compare];
            for index in 0..length_to_compare {
                let prefix_byte = prefix_buf[index];
                let current_byte = window_to_compare[index];
                if prefix_byte == current_byte || current_byte == WILDCARD {
                    // true match
                    continue;
                }
                if prefix_byte == WILDCARD {
                    // forced to adopt whatever is in the current window
                    prefix_buf[index] = current_byte;
                    continue;
                }
                // no match, bail
                continue 'length_loop;
            }
        }
        // all repeat matched, minimum found
        // println!("{possible_length} found for {}", u8str(barcode));
        return possible_length as u32;
    }
    // all shorter lengths tested, must use the entire barcode
    barcode.len() as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    const PART1_ANSWER: u32 = 7909;
    const PART2_ANSWER: u32 = 1989;

    #[test]
    fn test_part1() {
        assert_eq!(part1(b"rgbrgbrgbr"), 3, "rgbrgbrgbr failed");
        assert_eq!(part1(b"?rv"), 2, "?rv failed");
        assert_eq!(part1(b"o??v???y"), 5, "o??v???y failed");
        assert_eq!(part1(b"??bg?v??"), 4, "??bg?v?? failed");
        assert_eq!(part1(b"??b?????"), 1, "??b????? failed");
        assert_eq!(part1(b"???"), 1, "??? failed");
        assert_eq!(
            part1(
                b"rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???"
            ),
            16,
            "full run failed"
        );
        assert_eq!(part1(b"rrbbgg"), 6, "rgbbgr failed");
    }
    #[test]
    fn test_part2() {
        assert_eq!(part2(b"rgbrgbrgbr"), 3, "rgbrgbrgbr failed");
        assert_eq!(part2(b"?rv"), 2, "?rv failed");
        assert_eq!(part2(b"o??v???y"), 5, "o??v???y failed");
        assert_eq!(part2(b"??bg?v??"), 4, "??bg?v?? failed");
        assert_eq!(part2(b"??b?????"), 1, "??b????? failed");
        assert_eq!(part2(b"???"), 1, "??? failed");
        assert_eq!(
            part2(
                b"rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r"
            ),
            16,
            "full run failed"
        );
        assert_eq!(part2(b"rrbbgg"), 6, "rgbbgr failed");
    }

    #[test]
    fn test_part1_with_file() {
        let input = include_bytes!("../input/2026/day4.txt");
        let input = &input[..input.len() - 1];
        assert_eq!(part1(input), PART1_ANSWER);
    }

    #[test]
    fn test_part1_onehot_with_file() {
        let input = include_bytes!("../input/2026/day4.txt");
        let input = &input[..input.len() - 1];
        assert_eq!(part1_onehot(input), PART1_ANSWER);
    }

    #[test]
    fn test_part1_onehot_transposed_with_file() {
        let input = include_bytes!("../input/2026/day4.txt");
        let input = &input[..input.len() - 1];
        assert_eq!(part1_onehot_transposed(input), PART1_ANSWER);
    }

    #[test]
    fn test_part2_with_file() {
        let input = include_bytes!("../input/2026/day4.txt");
        let input = &input[..input.len() - 1];
        assert_eq!(part2(input), PART2_ANSWER);
    }

    #[test]
    fn test_part2_onehot_with_file() {
        let input = include_bytes!("../input/2026/day4.txt");
        let input = &input[..input.len() - 1];
        assert_eq!(part2_onehot(input), PART2_ANSWER);
    }

    #[test]
    fn test_part2_onehot_transposed_with_file() {
        let input = include_bytes!("../input/2026/day4.txt");
        let input = &input[..input.len() - 1];
        assert_eq!(part2_onehot_transposed(input), PART2_ANSWER);
    }
}
