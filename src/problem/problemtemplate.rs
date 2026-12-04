use crate::problem::{AutoTestable, OutputType, SolvableRequesite};

pub struct Problem#;

impl AutoTestable for Problem# {
    fn build_main_tests() -> Vec<(super::Filename, OutputType)> {
        vec![("inputs/problem#test1.txt", todo!())]
    }

    fn build_extra_tests() -> Vec<(super::Filename, OutputType)> {
        vec![("inputs/problem#test2.txt", todo!())]
    }
}

impl SolvableRequesite for Problem# {
    const TITLE: &str = todo!();

    const MAIN_INPUT_FILENAME: &str = "inputs/problem#.txt";

    fn compute_main(input: Box<dyn Iterator<Item = String>>) -> OutputType {
        todo!()
    }

    fn format_main(answer: OutputType) -> String {
        format!("{answer}")
    }

    const EXTRA_INPUT_FILENAME: &str = Self::MAIN_INPUT_FILENAME;

    fn compute_extra(input: Box<dyn Iterator<Item = String>>) -> Option<OutputType> {
        drop(input);
        None
    }

    fn format_extra(answer: OutputType) -> String {
        format!("{answer}")
    }
}
