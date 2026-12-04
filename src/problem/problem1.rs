use std::collections::HashMap;

use crate::problem::{AutoTestable, Filename, OutputType, SolvableRequesite};

pub struct Problem1;
type CurrentProblem = Problem1;
const INPUT_FILENAME: Filename = "inputs/p1/input.txt";

impl AutoTestable for CurrentProblem {
    fn main_tests() -> impl IntoIterator<Item = (Filename, OutputType)> {
        vec![("inputs/p1/test.txt", 186276)]
    }

    fn extra_tests() -> impl IntoIterator<Item = (Filename, OutputType)> {
        vec![("inputs/p1/test.txt", 193050)]
    }
}

impl SolvableRequesite for CurrentProblem {
    const TITLE: &str = "Dusty Shed";
    const MAIN_INPUT_FILENAME: &str = INPUT_FILENAME;
    const EXTRA_INPUT_FILENAME: &str = Self::MAIN_INPUT_FILENAME;

    fn compute_main(input: Box<dyn Iterator<Item = String>>) -> OutputType {
        let mut best_ids: [(Option<OutputType>, Option<usize>); 3] =
            [(None, None), (None, None), (None, None)];

        let mut manifest_count: HashMap<OutputType, usize> = HashMap::new();
        for current_id in input {
            let current_id = current_id
                .parse::<OutputType>()
                .expect("the problem said these are all valid IDs");
            let current_count: usize = match manifest_count.get_mut(&current_id) {
                Some(count_ref) => {
                    *count_ref += 1;
                    *count_ref
                }
                None => {
                    manifest_count.insert(current_id, 1);
                    1
                }
            };

            let mut is_ranked = false;
            for ranked_id_count in best_ids.iter_mut() {
                if ranked_id_count
                    .0
                    .as_ref()
                    .is_some_and(|ranked_id| ranked_id == &current_id)
                {
                    ranked_id_count.1 = Some(current_count);
                    is_ranked = true;
                    // each ID can only be ranked once.
                    break;
                }
            }

            if !is_ranked
                && (best_ids[2].0.is_none()
                    || best_ids[2]
                        .1
                        .is_some_and(|third_best_count| third_best_count < current_count))
            {
                best_ids[2] = (Some(current_id), Some(current_count));
            }
            if best_ids[1].1.unwrap_or(0) < best_ids[2].1.unwrap_or(0) {
                best_ids.swap(1, 2);
            }
            if best_ids[0].1.unwrap_or(0) < best_ids[1].1.unwrap_or(0) {
                best_ids.swap(0, 1);
            }
        }

        (best_ids[0].0.unwrap() * best_ids[1].0.unwrap() * best_ids[2].0.unwrap()) as OutputType
    }

    fn format_main(answer: OutputType) -> String {
        format!("The product of the top three counts is {answer} .")
    }

    fn compute_extra(input: Box<dyn Iterator<Item = String>>) -> Option<OutputType> {
        let mut manifest_count: HashMap<OutputType, usize> = HashMap::new();
        for current_id in input {
            let current_id = current_id
                .parse::<OutputType>()
                .expect("the problem said these are all valid IDs");
            match manifest_count.get_mut(&current_id) {
                Some(count_ref) => {
                    *count_ref += 1;
                }
                None => {
                    manifest_count.insert(current_id, 1);
                }
            };
        }
        let mut best_ids: [(Option<OutputType>, Option<usize>); 3] =
            [(None, None), (None, None), (None, None)];

        for (current_id, current_count) in manifest_count.into_iter() {
            if best_ids[2].0.is_none()
                || best_ids[2]
                    .1
                    .is_some_and(|third_best_count| third_best_count > current_count)
            {
                best_ids[2] = (Some(current_id), Some(current_count));
            }
            if best_ids[1].1.unwrap_or(usize::MAX) > best_ids[2].1.unwrap_or(usize::MAX) {
                best_ids.swap(1, 2);
            }
            if best_ids[0].1.unwrap_or(usize::MAX) > best_ids[1].1.unwrap_or(usize::MAX) {
                best_ids.swap(0, 1);
            }
        }

        Some(
            (best_ids[0].0.unwrap() * best_ids[1].0.unwrap() * best_ids[2].0.unwrap())
                as OutputType,
        )
    }

    fn format_extra(answer: OutputType) -> String {
        format!("The product of the bottom three counts is {answer} .")
    }
}
