pub mod problem1;
pub mod problem2;
pub mod problem3;
pub mod problem4;

use std::fs::File;
use std::io::{BufRead, BufReader};

pub fn get_all_problems() -> Vec<Box<dyn Testable>> {
    vec![
        Box::new(problem1::Problem1),
        Box::new(problem2::Problem2),
        Box::new(problem3::Problem3),
        Box::new(problem4::Problem4),
    ]
}

pub type OutputType = i64;

pub trait Solvable {
    fn title(&self) -> &'static str;
    fn solve_main(&self) -> OutputType;
    fn format_main(&self, answer: OutputType) -> String;
    fn solve_extra(&self) -> Option<OutputType>;
    fn format_extra(&self, answer: OutputType) -> String;
}

pub trait Testable: Solvable {
    fn test_main(&self) -> Result<(), Vec<(usize, OutputType, OutputType)>>;
    fn test_extra(&self) -> Option<Result<(), Vec<(usize, OutputType, OutputType)>>>;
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
    fn build_main_tests() -> Vec<(Filename, OutputType)>;
    fn test_main() -> Result<(), Vec<(usize, OutputType, OutputType)>> {
        let mut test_failures = Vec::new();
        for (test_index, &(filename, expected_answer)) in
            Self::build_main_tests().iter().enumerate()
        {
            let experimental_answer = Self::compute_main(stream_file(filename));
            if experimental_answer != expected_answer {
                test_failures.push((test_index, experimental_answer, expected_answer));
            }
        }
        if test_failures.len() > 0 {
            Err(test_failures)
        } else {
            Ok(())
        }
    }

    fn build_extra_tests() -> Vec<(Filename, OutputType)>;
    fn test_extra() -> Option<Result<(), Vec<(usize, OutputType, OutputType)>>> {
        let mut failed_tests = Vec::new();
        for (test_index, &(filename, expected_answer)) in
            Self::build_extra_tests().iter().enumerate()
        {
            match Self::compute_extra(stream_file(filename)) {
                None => return None,
                Some(experimental_answer) => {
                    if experimental_answer != expected_answer {
                        failed_tests.push((test_index, experimental_answer, expected_answer));
                    }
                }
            }
        }
        if failed_tests.len() > 0 {
            Some(Err(failed_tests))
        } else {
            Some(Ok(()))
        }
    }
}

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

impl<Problem: AutoTestable> Testable for Problem {
    fn test_main(&self) -> Result<(), Vec<(usize, OutputType, OutputType)>> {
        Self::test_main()
    }

    fn test_extra(&self) -> Option<Result<(), Vec<(usize, OutputType, OutputType)>>> {
        Self::test_extra()
    }
}
