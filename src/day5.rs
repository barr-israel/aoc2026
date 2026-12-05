use std::mem::{replace, swap};

use aoc_runner_derive::aoc;

#[derive(Clone, Copy, Debug)]
enum Button {
    Append(u8),
    Multiply(u8),
    Divide(u8),
    Replace(u8, u8),
    Oct,
    Backspace,
}

const fn dec_to_oct(mut decimal: u32) -> u32 {
    let mut acc = 0u32;
    let mut current_mult = 1u32;
    while decimal != 0 {
        let digit = decimal % 8;
        decimal /= 8;
        acc += digit * current_mult;
        current_mult *= 10;
    }
    acc
}

const fn replace_digit(value: u32, from: u8, to: u8) -> u32 {
    let from = from as u32;
    let to = to as u32;
    let d0 = value % 10;
    let d1 = (value / 10) % 10;
    let d2 = (value / 100) % 10;
    let d3 = (value / 1000) % 10;
    let d0_replaced = d0 == from;
    let d1_replaced = (d1 == from) & (value >= 10);
    let d2_replaced = (d2 == from) & (value >= 100);
    let d3_replaced = (d3 == from) & (value >= 1000);
    let d0_diff = d0_replaced as i32;
    let d1_diff = d1_replaced as i32 * 10;
    let d2_diff = d2_replaced as i32 * 100;
    let d3_diff = d3_replaced as i32 * 1000;
    let digit_diff = to as i32 - from as i32;
    let total_diff = (d0_diff + d1_diff + d2_diff + d3_diff) * digit_diff;
    value.wrapping_add_signed(total_diff)
}

static OCT_TABLE: [u32; 10000] = {
    let mut oct_table = [0u32; 10000];
    let mut i = 0usize;
    while i < oct_table.len() {
        oct_table[i] = dec_to_oct(i as u32);
        i += 1;
    }
    oct_table
};

const MAX_VALUE: usize = 10000;
struct Day5State {
    visited: [bool; MAX_VALUE + 1],
    current_values: Vec<u32>,
    next_values: Vec<u32>,
    values_sum: u32,
}

impl Day5State {
    fn new() -> Self {
        let mut visited = [false; MAX_VALUE + 1];
        visited[0] = true;
        visited[MAX_VALUE] = true; // sink for values over MAX_VALUE
        let mut current_values = Vec::with_capacity(MAX_VALUE);
        current_values.push(0);
        Self {
            visited,
            current_values,
            next_values: Vec::with_capacity(MAX_VALUE),
            values_sum: 0,
        }
    }

    fn finish_round(&mut self) {
        swap(&mut self.current_values, &mut self.next_values);
        self.next_values.clear();
    }

    fn apply_to_current(&mut self, f: impl Fn(u32) -> u32) {
        let mut filled_index = self.next_values.len();
        for current_value in self.current_values.iter() {
            let next_value = f(*current_value).min(MAX_VALUE as u32);
            // SAFETY: these vectors are always reserved with MAX_SIZE
            unsafe {
                self.next_values
                    .as_mut_ptr()
                    .add(filled_index)
                    .write(next_value)
            };
            let new = !replace(&mut self.visited[next_value as usize], true);
            filled_index += new as usize;
            self.values_sum += new as u32 * next_value;
        }
        // SAFETY: the loop above filled up to that index
        unsafe { self.next_values.set_len(filled_index) };
    }
}

impl Button {
    fn new(text_representation: &[u8]) -> Self {
        match text_representation.len() {
            1 => {
                // can only be an append
                Self::Append(text_representation[0] - b'0')
            }
            2 => {
                // Mul or Div
                if text_representation[0] == b'*' {
                    Self::Multiply(text_representation[1] - b'0')
                } else {
                    Self::Divide(text_representation[1] - b'0')
                }
            }
            3 => Self::Oct,
            4 => {
                // bksp or replace
                if text_representation[1] == b'-' {
                    Self::Replace(text_representation[0] - b'0', text_representation[3] - b'0')
                } else {
                    Self::Backspace
                }
            }
            _ => unreachable!("invalid button representation"),
        }
    }

    fn apply_all(self, state: &mut Day5State) {
        match self {
            Button::Append(value) => state.apply_to_current(|v| v * 10 + value as u32),
            Button::Multiply(value) => state.apply_to_current(|v| v * value as u32),
            Button::Divide(value) => state.apply_to_current(|v| v / value as u32),
            Button::Replace(from, to) => state.apply_to_current(|v| replace_digit(v, from, to)),
            Button::Oct => state.apply_to_current(|v| OCT_TABLE[v as usize]),
            Button::Backspace => state.apply_to_current(|v| v / 10),
        }
    }
}

#[aoc(day5, part1)]
pub fn part1(input: &[u8]) -> u32 {
    // extract the available buttons from the text
    let buttons: Vec<Button> = input
        .split(|&c| (c == b'[') | (c == b']'))
        .skip(1)
        .step_by(2)
        .map(Button::new)
        .collect();
    let mut state = Day5State::new();
    const BUTTON_PRESSES: u8 = 3;
    for _ in 0..BUTTON_PRESSES {
        // apply all buttons to each new value
        for button in buttons.iter() {
            button.apply_all(&mut state);
        }
        // println!("{next_values:?}");
        state.finish_round();
    }
    state.values_sum
}

#[aoc(day5, part2)]
pub fn part2(input: &[u8]) -> u32 {
    // println!("{}", u8str(input));
    // extract the available buttons from the text
    let buttons: Vec<Button> = input
        .split(|&c| (c == b'[') | (c == b']'))
        .skip(1)
        .step_by(2)
        .map(Button::new)
        .collect();
    // println!("{buttons:?}");
    let mut state = Day5State::new();
    'outer_loop: loop {
        // apply all buttons to each new value
        for button in buttons.iter() {
            button.apply_all(&mut state);
        }
        if state.next_values.is_empty() {
            break 'outer_loop;
        }
        // println!("{next_values:?}");
        state.finish_round();
    }
    state.values_sum
}

#[cfg(test)]
mod tests {
    use super::*;

    const PART1_ANSWER: u32 = 22118;
    const PART2_ANSWER: u32 = 43595896;

    #[test]
    fn test_part1() {
        assert_eq!(part1(b"[9] [*9] [/2] [1->9] [oct] [bksp]"), 4268);
    }
    #[test]
    fn test_part2() {
        assert_eq!(part2(b"[9] [*9] [/2] [1->9] [oct] [bksp]"), 35332647);
    }

    #[test]
    fn test_part1_with_file() {
        let input = include_bytes!("../input/2026/day5.txt");
        let input = &input[..input.len() - 1];
        assert_eq!(part1(input), PART1_ANSWER);
    }

    #[test]
    fn test_part2_with_file() {
        let input = include_bytes!("../input/2026/day5.txt");
        let input = &input[..input.len() - 1];
        assert_eq!(part2(input), PART2_ANSWER);
    }
}
