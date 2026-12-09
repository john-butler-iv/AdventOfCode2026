pub mod problem1;
pub mod problem2;
pub mod problem3;
pub mod problem4;
pub mod problem5;
pub mod problem6;
pub mod problem7;
pub mod problem8;

use std::fs::File;
use std::io::{BufRead, BufReader};

pub fn get_all_problems() -> Vec<Box<dyn Testable>> {
    vec![
        Box::new(problem1::Problem1),
        Box::new(problem2::Problem2),
        Box::new(problem3::Problem3),
        Box::new(problem4::Problem4),
        Box::new(problem5::Problem5),
        Box::new(problem6::Problem6),
        Box::new(problem7::Problem7),
        Box::new(problem8::Problem8),
    ]
}

pub type OutputType = i128;

pub trait Solvable {
    fn title(&self) -> &'static str;
    fn solve_main(&self) -> OutputType;
    fn format_main(&self, answer: OutputType) -> String;
    fn solve_extra(&self) -> Option<OutputType>;
    fn format_extra(&self, answer: OutputType) -> String;
}

#[derive(Debug, Copy, Clone)]
pub struct FailedTestOutput {
    pub failed_index: usize,
    pub experimental_output: OutputType,
    pub expected_answer: OutputType,
}
pub trait Testable: Solvable {
    fn test_main(&self) -> Result<(), Vec<FailedTestOutput>>;
    fn test_extra(&self) -> Option<Result<(), Vec<FailedTestOutput>>>;
}

trait SolvableRequesite {
    const TITLE: &str;

    const MAIN_INPUT_FILENAME: &str;
    fn compute_main(input: Box<dyn Iterator<Item = String>>) -> OutputType;
    fn format_main(answer: OutputType) -> String;

    const EXTRA_INPUT_FILENAME: &str;
    fn compute_extra(input: Box<dyn Iterator<Item = String>>) -> Option<OutputType>;
    fn format_extra(answer: OutputType) -> String;
}

fn stream_file(filename: &str) -> Box<impl Iterator<Item = String>> {
    let file = File::open(filename).unwrap();
    let reader = BufReader::new(file);

    Box::new(reader.lines().map(|line| line.unwrap()))
}

type Filename = &'static str;
trait AutoTestable: SolvableRequesite {
    fn main_tests() -> impl IntoIterator<Item = (Filename, OutputType)>;
    fn test_main() -> Result<(), Vec<FailedTestOutput>> {
        let mut test_failures = Vec::new();
        for (test_index, (filename, expected_answer)) in Self::main_tests().into_iter().enumerate()
        {
            let experimental_output = Self::compute_main(stream_file(filename));
            if experimental_output != expected_answer {
                test_failures.push(FailedTestOutput {
                    failed_index: test_index,
                    experimental_output,
                    expected_answer,
                });
            }
        }

        if test_failures.is_empty() {
            Ok(())
        } else {
            Err(test_failures)
        }
    }

    fn extra_tests() -> impl IntoIterator<Item = (Filename, OutputType)>;
    fn test_extra() -> Option<Result<(), Vec<FailedTestOutput>>> {
        #[allow(clippy::question_mark)] // I think this spelling is more clear for my intent
        if Self::compute_extra(stream_file(Self::EXTRA_INPUT_FILENAME)).is_none() {
            return None;
        }

        let mut failed_tests = Vec::new();
        for (test_index, (filename, expected_answer)) in Self::extra_tests().into_iter().enumerate()
        {
            let experimental_output = Self::compute_extra(stream_file(filename))?;
            if experimental_output != expected_answer {
                failed_tests.push(FailedTestOutput {
                    failed_index: test_index,
                    experimental_output,
                    expected_answer,
                });
            }
        }

        if failed_tests.is_empty() {
            Some(Ok(()))
        } else {
            Some(Err(failed_tests))
        }
    }
}

// We need these methods that run off of an instance so that we can actually construct a v-table with `dyn` references
impl<Problem: SolvableRequesite> Solvable for Problem {
    fn title(&self) -> &'static str {
        Self::TITLE
    }

    fn solve_main(&self) -> OutputType {
        Self::compute_main(stream_file(Self::MAIN_INPUT_FILENAME))
    }

    fn format_main(&self, answer: OutputType) -> String {
        Self::format_main(answer)
    }

    fn solve_extra(&self) -> Option<OutputType> {
        Self::compute_extra(stream_file(Self::EXTRA_INPUT_FILENAME))
    }

    fn format_extra(&self, answer: OutputType) -> String {
        Self::format_extra(answer)
    }
}

// We need these methods that run off of an instance so that we can actually construct a v-table with `dyn` references
impl<Problem: AutoTestable> Testable for Problem {
    fn test_main(&self) -> Result<(), Vec<FailedTestOutput>> {
        Self::test_main()
    }

    fn test_extra(&self) -> Option<Result<(), Vec<FailedTestOutput>>> {
        Self::test_extra()
    }
}
