use crate::problem::{AutoTestable, Filename, OutputType, SolvableRequesite};

pub struct Problem4;
type CurrentProblem = Problem4;
const INPUT_FILENAME: Filename = "inputs/p4/input.txt";

impl AutoTestable for CurrentProblem {
    fn main_tests() -> impl IntoIterator<Item = (Filename, OutputType)> {
        vec![
            ("inputs/p4/test1.txt", 3),
            ("inputs/p4/test2.txt", 2),
            ("inputs/p4/test3.txt", 5),
            ("inputs/p4/test4.txt", 4),
            ("inputs/p4/test5.txt", 1),
            ("inputs/p4/test6.txt", 1),
            ("inputs/p4/test7.txt", 16),
        ]
    }

    fn extra_tests() -> impl IntoIterator<Item = (Filename, OutputType)> {
        vec![("inputs/p4/test8.txt", 16)]
    }
}

fn compute_single_barcode(barcode: String) -> usize {
    for instruction_count in 1..barcode.len() {
        if is_barcode_n_repunit(&barcode, instruction_count) {
            return instruction_count;
        }
    }
    barcode.len()
}

fn is_barcode_n_repunit(barcode: &str, rep_length: usize) -> bool {
    const MAX_SIZE: usize = 2048;
    let mut instructions: [Option<u8>; MAX_SIZE] = [None; MAX_SIZE];

    for codepiece in barcode.as_bytes().chunks(rep_length) {
        for (instruction_index, &color) in codepiece.iter().enumerate() {
            if color == b'?' {
                continue;
            }

            match instructions[instruction_index] {
                None => {
                    instructions[instruction_index] = Some(color);
                }
                Some(instruction) if instruction == color => {
                    // it's alright
                }
                _ => {
                    return false;
                }
            }
        }
    }
    true
}

impl SolvableRequesite for CurrentProblem {
    const TITLE: &str = "Perilous Pier";
    const MAIN_INPUT_FILENAME: &str = INPUT_FILENAME;
    const EXTRA_INPUT_FILENAME: &str = Self::MAIN_INPUT_FILENAME;

    fn compute_main(input: Box<dyn Iterator<Item = String>>) -> OutputType {
        input.map(compute_single_barcode).sum::<usize>() as OutputType
    }

    fn format_main(answer: OutputType) -> String {
        format!("You need {answer} total instructions to reprint all of the barcodes.")
    }

    fn compute_extra(input: Box<dyn Iterator<Item = String>>) -> Option<OutputType> {
        let mut full_barcode = String::new();
        for barcode_piece in input {
            full_barcode += &barcode_piece;
        }

        Some(compute_single_barcode(full_barcode) as OutputType)
    }

    fn format_extra(answer: OutputType) -> String {
        format!("You need {answer} total instructions to reprint the single barcode.")
    }
}
