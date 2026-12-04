use crate::problem::{AutoTestable, Filename, OutputType, SolvableRequesite};

pub struct Problem3;
type CurrentProblem = Problem3;
const INPUT_FILENAME: Filename = "inputs/p3/input.txt";

impl AutoTestable for CurrentProblem {
    fn main_tests() -> impl IntoIterator<Item = (Filename, OutputType)> {
        vec![
            ("inputs/p3/test1.txt", 1),
            ("inputs/p3/test2.txt", 1),
            ("inputs/p3/test3.txt", 1),
            ("inputs/p3/test4.txt", 1),
            ("inputs/p3/test5.txt", 2),
            ("inputs/p3/test6.txt", 2),
            ("inputs/p3/test7.txt", 2),
            ("inputs/p3/test8.txt", 2),
            ("inputs/p3/test9.txt", 5),
            ("inputs/p3/test10.txt", 30),
        ]
    }

    fn extra_tests() -> impl IntoIterator<Item = (Filename, OutputType)> {
        vec![
            ("inputs/p3/test11.txt", 1),
            ("inputs/p3/test12.txt", 1),
            ("inputs/p3/test13.txt", 1),
            ("inputs/p3/test14.txt", 1),
            ("inputs/p3/test15.txt", 6),
            ("inputs/p3/test16.txt", 6),
            ("inputs/p3/test17.txt", 5),
            ("inputs/p3/test18.txt", 196),
        ]
    }
}

impl SolvableRequesite for CurrentProblem {
    const TITLE: &str = "Foggy Forrest";
    const MAIN_INPUT_FILENAME: &str = INPUT_FILENAME;
    const EXTRA_INPUT_FILENAME: &str = Self::MAIN_INPUT_FILENAME;

    fn compute_main(input: Box<dyn Iterator<Item = String>>) -> OutputType {
        let tree_plot: Vec<Vec<bool>> = input
            .map(|line| line.chars().map(|ch| ch == '#').collect())
            .collect();

        let height = tree_plot.len();
        let width = tree_plot[0].len();

        let mut total_squares = 0;
        for (r, row) in tree_plot.iter().enumerate() {
            for (c, _) in row.iter().enumerate().filter(|(_, is_tree)| **is_tree) {
                for dist in 1..std::cmp::min(height - r, width - c) {
                    if tree_plot[r + dist][c]
                        && tree_plot[r][c + dist]
                        && tree_plot[r + dist][c + dist]
                    {
                        total_squares += 1;
                    }
                }
            }
        }

        total_squares
    }

    fn format_main(answer: OutputType) -> String {
        format!("There are {answer} squares in the forest")
    }

    fn compute_extra(input: Box<dyn Iterator<Item = String>>) -> Option<OutputType> {
        let tree_plot: Vec<Vec<bool>> = input
            .map(|line| line.chars().map(|ch| ch == '#').collect())
            .collect();

        let plot_height = tree_plot.len();
        let plot_width = tree_plot[0].len();

        let mut total_squares = 0;
        for (r, row) in tree_plot.iter().enumerate() {
            for (c, _) in row.iter().enumerate().filter(|&(_, &is_tree)| is_tree) {
                for rise in 0..=std::cmp::min(c, plot_height - r - 1) {
                    for run in 1..=std::cmp::min(plot_height - r - 1 - rise, plot_width - c - 1) {
                        if rise == 0 && run == 0 {
                            continue;
                        }
                        if tree_plot[r + rise][c + run]
                            && tree_plot[r + run][c - rise]
                            && tree_plot[r + rise + run][c - rise + run]
                        {
                            total_squares += 1;
                        }
                    }
                }
            }
        }

        Some(total_squares as OutputType)
    }

    fn format_extra(answer: OutputType) -> String {
        format!("There are {answer} tilted squares in the forest")
    }
}
