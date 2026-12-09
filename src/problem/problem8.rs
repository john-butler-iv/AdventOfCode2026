use std::collections::VecDeque;

use crate::problem::{AutoTestable, Filename, OutputType, SolvableRequesite};

pub struct Problem8;
type CurrentProblem = Problem8;
const INPUT_FILENAME: Filename = "inputs/p8/input.txt";

impl AutoTestable for CurrentProblem {
    fn main_tests() -> impl IntoIterator<Item = (Filename, OutputType)> {
        vec![(
            "inputs/p8/test.txt",
            i64::from_be_bytes(*b"dceacbed") as OutputType,
        )]
    }

    fn extra_tests() -> impl IntoIterator<Item = (Filename, OutputType)> {
        vec![]
    }
}

impl SolvableRequesite for CurrentProblem {
    const TITLE: &str = "Word Pass";

    const MAIN_INPUT_FILENAME: &str = INPUT_FILENAME;
    const EXTRA_INPUT_FILENAME: &str = Self::MAIN_INPUT_FILENAME;

    fn compute_main(mut input: Box<dyn Iterator<Item = String>>) -> OutputType {
        let seed = input.next().expect("valid input given");
        assert_eq!(&seed[..6], "Seed: ");
        let seed = &seed[6..].bytes().collect::<Vec<_>>();

        let start_index = input.next().expect("valid input given");
        assert_eq!(&start_index[..16], "Password start: ");
        let start_index: usize = start_index[16..]
            .parse::<usize>()
            .expect("valid input given")
            - 1;

        let password_length = input.next().expect("valid input given");
        assert_eq!(&password_length[..17], "Password length: ");
        let password_length: usize = password_length[17..].parse().expect("valid input given");

        // real v
        // abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccdceacbedeacc
        // abccdedeaceacbeacbedccbedccabedccaededccaedebdccaedebcaccaedebcaeccaed
        // exp ^

        let mut generator = PasswordGenerator::with_seed(seed);

        let mut password: String = "".into();

        for index in start_index..(start_index + password_length) {
            password += &String::from(char::from_u32(generator.get(index) as u32).unwrap());
        }

        to_i128(password)
    }

    fn format_main(answer: OutputType) -> String {
        format!("The pass password word is {}", to_string(answer))
    }

    fn compute_extra(input: Box<dyn Iterator<Item = String>>) -> Option<OutputType> {
        drop(input); // this is to avoid the "unused variable" compiler warning
        None
    }

    fn format_extra(answer: OutputType) -> String {
        format!("{answer}")
    }
}

fn to_i128(byte_str: String) -> OutputType {
    let mut bytes = [0u8; 16];
    for (i, byte) in byte_str.bytes().enumerate() {
        bytes[i + (16 - byte_str.len())] = byte;
    }
    OutputType::from_be_bytes(bytes)
}
fn to_string(formal_answer: OutputType) -> String {
    formal_answer
        .to_be_bytes()
        .iter()
        .flat_map(|&byte| {
            if byte == 0 {
                None
            } else {
                char::from_u32(byte as u32)
            }
        })
        .collect()
}

struct PasswordGenerator {
    char_queue: VecDeque<u8>,
    current_word: VecDeque<u8>,
    current_word_index: usize,
}

impl PasswordGenerator {
    pub fn with_seed(seed: &[u8]) -> Self {
        let mut char_queue = VecDeque::new();
        for &ch in seed {
            char_queue.push_back(ch);
        }

        let mut current_word = VecDeque::new();
        current_word.push_back(char_queue.pop_front().expect("non-empty seed given"));

        PasswordGenerator {
            char_queue,
            current_word,
            current_word_index: 0,
        }
    }

    fn extend_seed(&mut self) {
        for &ch in self.current_word.iter().rev() {
            self.char_queue.push_back(ch);
        }
        self.current_word.pop_front();
        self.current_word
            .push_back(self.char_queue[self.current_word_index]);
        self.current_word
            .push_back(self.char_queue[self.current_word_index + 1]);
        self.current_word_index += 2;
    }

    fn get(&mut self, index: usize) -> u8 {
        while self.char_queue.len() <= (index - 1) {
            self.extend_seed();
        }
        self.char_queue[index - 1]
    }
}
