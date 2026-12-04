use crate::problem::{AutoTestable, Filename, OutputType, SolvableRequesite};

pub struct Problem#;
type CurrentProblem = Problem#;
const INPUT_FILENAME: Filename =  "inputs/p#/input.txt"; 

impl AutoTestable for CurrentProblem {
    fn build_main_tests() -> impl IntoIterator<Item = (Filename, OutputType)> {
        vec![
            ("inputs/p#/test.txt", todo!()),
            ("inputs/p#/test.txt", todo!()),
        ]
    }

    fn build_extra_tests() -> impl IntoIterator<Item = (Filename, OutputType)> {
        vec![
            ("inputs/p#/test.txt", todo!()),
            ("inputs/p#/test.txt", todo!()),
        ]
    }
}

impl SolvableRequesite for CurrentProblem {
    const TITLE: &str = todo!();

    const MAIN_INPUT_FILENAME: &str = INPUT_FILENAME;
    const EXTRA_INPUT_FILENAME: &str = Self::MAIN_INPUT_FILENAME;

    fn compute_main(input: Box<dyn Iterator<Item = String>>) -> OutputType {
        drop(input); // this is to avoid the "unused variable" compiler warning
        todo!()
    }

    fn format_main(answer: OutputType) -> String {
        format!("{answer}")
    }

    fn compute_extra(input: Box<dyn Iterator<Item = String>>) -> Option<OutputType> {
        drop(input); // this is to avoid the "unused variable" compiler warning
        None
    }

    fn format_extra(answer: OutputType) -> String {
        format!("{answer}")
    }
}
