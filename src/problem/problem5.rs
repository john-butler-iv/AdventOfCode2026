use std::collections::HashSet;

use crate::problem::{AutoTestable, Filename, OutputType, SolvableRequesite};

pub struct Problem5;
type CurrentProblem = Problem5;
const INPUT_FILENAME: Filename = "inputs/p5/input.txt";

impl AutoTestable for CurrentProblem {
    fn main_tests() -> impl IntoIterator<Item = (Filename, OutputType)> {
        vec![("inputs/p5/test.txt", 4268)]
    }

    fn extra_tests() -> impl IntoIterator<Item = (Filename, OutputType)> {
        vec![("inputs/p5/test.txt", 35332647)]
    }
}

impl SolvableRequesite for CurrentProblem {
    const TITLE: &str = "Rhythmic Factory";

    const MAIN_INPUT_FILENAME: &str = INPUT_FILENAME;
    const EXTRA_INPUT_FILENAME: &str = Self::MAIN_INPUT_FILENAME;

    fn compute_main(input: Box<dyn Iterator<Item = String>>) -> OutputType {
        let mut buttons: Vec<Button> = Vec::new();
        for line in input {
            for button_text in line.split(' ') {
                buttons.push(Button::from(button_text))
            }
        }

        const ALLOWED_PRESSES: usize = 3;
        let mut possible_numbers: HashSet<OutputType> = HashSet::new();
        possible_numbers.insert(0);

        let mut allowed_numbers: Vec<OutputType> = vec![0];
        for _ in 1..=ALLOWED_PRESSES {
            let mut new_numbers: Vec<OutputType> = Vec::new();
            for number in allowed_numbers.iter() {
                for button in buttons.iter() {
                    let new_number = button.apply(*number).unwrap();

                    let is_new_number = possible_numbers.insert(new_number);
                    if is_new_number {
                        new_numbers.push(new_number)
                    }
                }
            }

            allowed_numbers = new_numbers;
        }

        possible_numbers.iter().sum()
    }

    fn format_main(answer: OutputType) -> String {
        format!("{answer} is the sum of all allowed times you can reach from three button")
    }

    fn compute_extra(input: Box<dyn Iterator<Item = String>>) -> Option<OutputType> {
        let mut buttons: Vec<Button> = Vec::new();
        for line in input {
            for button_text in line.split(' ') {
                buttons.push(Button::from(button_text))
            }
        }

        let mut possible_numbers: HashSet<OutputType> = HashSet::new();
        possible_numbers.insert(0);

        let mut allowed_numbers: Vec<OutputType> = vec![0];
        while !allowed_numbers.is_empty() {
            let mut new_numbers: Vec<OutputType> = Vec::new();
            for number in allowed_numbers.iter() {
                for button in buttons.iter() {
                    let new_number = button.apply(*number).unwrap();
                    if new_number >= 10_000 {
                        continue;
                    }

                    let is_new_number = possible_numbers.insert(new_number);
                    if is_new_number {
                        new_numbers.push(new_number)
                    }
                }
            }

            allowed_numbers = new_numbers;
        }

        Some(possible_numbers.iter().sum())
    }

    fn format_extra(answer: OutputType) -> String {
        format!("{answer} is the sum of all 4-digit times")
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
enum Button {
    Normal(OutputType),   // [X]
    Multiply(OutputType), // [*X]
    Divide(OutputType),   // [/X]
    DigitalSwap(u8, u8),  // [A->B]
    OctalInterperet,      // [Oct]
    Backspace,            // [bksp]
}

impl Button {
    fn apply(&self, cook_time: OutputType) -> Option<OutputType> {
        match self {
            Button::Normal(digit) => Some(cook_time * 10 + digit),
            Button::Multiply(factor) => Some(cook_time * factor),
            Button::Divide(dividend) => Some(cook_time / dividend),
            Button::DigitalSwap(digit_from, digit_to) => {
                let digit_from = &[*digit_from];
                let digit_to = &[*digit_to];
                let digit_from = str::from_utf8(digit_from).expect("Valid input given");
                let digit_to = str::from_utf8(digit_to).expect("Valid input given");
                Some(
                    cook_time
                        .to_string()
                        .replace(digit_from, digit_to)
                        .parse()
                        .expect("digit_from and digit_to are validated as digits"),
                )
            }
            Button::OctalInterperet => format!("{cook_time:o}").parse().ok(),
            Button::Backspace => {
                if cook_time < 10 {
                    Some(0)
                } else {
                    let cook_time_str = cook_time.to_string();
                    Some(cook_time_str[..cook_time_str.len() - 1].parse().unwrap())
                }
            }
        }
    }
}
impl From<&str> for Button {
    fn from(button_text: &str) -> Button {
        assert_eq!(&button_text[..1], "[");
        assert_eq!(&button_text[button_text.len() - 1..], "]");
        let button_text = &button_text[1..button_text.len() - 1];

        if button_text == "bksp" {
            Button::Backspace
        } else if button_text == "oct" {
            Button::OctalInterperet
        } else if &button_text[..1] == "*" {
            Button::Multiply(button_text[1..].parse().expect("Valid input given"))
        } else if &button_text[..1] == "/" {
            Button::Divide(button_text[1..].parse().expect("Valid input give"))
        } else if let Some((digit_from, digit_to)) = button_text.split_once('>') {
            assert_eq!(&digit_from[digit_from.len() - 1..], "-");
            let digit_from = &digit_from[0..digit_from.len() - 1];
            let digit_from = digit_from.as_bytes();
            assert_eq!(digit_from.len(), 1);
            let digit_from = digit_from[0];
            assert!(digit_from.is_ascii_digit());

            let digit_to = digit_to.as_bytes();
            assert_eq!(digit_to.len(), 1);
            let digit_to = digit_to[0];
            assert!(digit_to.is_ascii_digit());

            Button::DigitalSwap(digit_from, digit_to)
        } else {
            Button::Normal(button_text.parse().expect("Valid input given"))
        }
    }
}
