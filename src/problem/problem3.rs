use crate::problem::{AutoTestable, OutputType, SolvableRequesite};

pub struct Problem3;

impl AutoTestable for Problem3 {
    fn build_main_tests() -> Vec<(super::Filename, OutputType)> {
        vec![("inputs/problem3test.txt", 5)]
    }

    fn build_extra_tests() -> Vec<(super::Filename, OutputType)> {
        vec![
            ("inputs/problem3test1.txt", 1),
            ("inputs/problem3test2.txt", 1),
            ("inputs/problem3test3.txt", 1),
            ("inputs/problem3test4.txt", 1),
            ("inputs/problem3test5.txt", 6),
            ("inputs/problem3test6.txt", 6),
            ("inputs/problem3test7.txt", 5),
            ("inputs/problem3test8.txt", 196),
        ]
    }
}

impl SolvableRequesite for Problem3 {
    const TITLE: &str = "Foggy Forrest";

    const MAIN_INPUT_FILENAME: &str = "inputs/problem3.txt";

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

    const EXTRA_INPUT_FILENAME: &str = "inputs/problem3.txt";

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
