mod problem;

fn main() {
    let problem_list = problem::get_all_problems();

    // Skipping the last problem here because if the extra test fails, I still want to output the main solution
    if validate_solutions(
        problem_list[..(problem_list.len() - 1)]
            .iter()
            .map(|problem| problem.as_ref()),
    )
    .is_err()
    {
        return;
    }

    let last_problem = problem_list
        .last()
        .expect("I have solved at least one problem")
        .as_ref();
    run_single_problem(problem_list.len(), last_problem);

    // if there was a failure in the last problem or if the extra solution hasn't been implemented, I probably want to do that over running a specific solution. Don't polute std::out
    if last_problem.test_main().is_err() || last_problem.test_extra().is_none_or(|res| res.is_err())
    {
        //return;
    }

    prompt_other_problems(&problem_list);
}

fn validate_solutions<'a>(
    problems: impl IntoIterator<Item = &'a dyn problem::Testable>,
) -> Result<(), ()> {
    let mut all_tests_pass = true;
    for (problem_index, problem) in problems.into_iter().enumerate() {
        let main_passed = test_single_main(problem, true);
        let extra_passed = test_single_extra(problem, true);

        if main_passed.is_err() || extra_passed.is_err() {
            describe_problem(problem_index + 1, problem);
            _ = test_single_main(problem, false);
            _ = test_single_extra(problem, false);
        }

        // want to print all failures, not just the first one
        all_tests_pass &= main_passed.is_ok() && extra_passed.is_ok();
    }
    all_tests_pass.ok_or(())
}

fn describe_problem(problem_number: usize, problem: &dyn problem::Solvable) {
    println!("Day {problem_number} - {}", problem.title());
    println!();
}
fn run_single_problem(problem_number: usize, problem: &dyn problem::Testable) {
    describe_problem(problem_number, problem);

    if !test_single_main(problem, false).is_ok() {
        return;
    }
    run_single_main(problem);

    if !test_single_extra(problem, false).is_ok() {
        return;
    }
    run_single_extra(problem);
}

fn run_single_main(problem: &dyn problem::Solvable) {
    let main_answer = problem.solve_main();
    println!("Main solution:");
    println!(" {}", problem.format_main(main_answer));
    println!();
}
fn run_single_extra(problem: &dyn problem::Solvable) {
    if let Some(extra_answer) = problem.solve_extra() {
        println!("Extra solution:");
        println!(" {}", problem.format_extra(extra_answer));
        println!();
    }
}

fn test_single_main(problem: &dyn problem::Testable, suppress_print: bool) -> Result<(), ()> {
    if let Err(failures) = problem.test_main() {
        if !suppress_print {
            println!(
                "{} of the main solution's test did not pass.",
                failures.len()
            );
            for failure in failures {
                println!(
                    "\tFor test {}, got {} instead of {}",
                    failure.failed_index, failure.experimental_output, failure.expected_answer
                );
            }
            println!();
        }
        Err(())
    } else {
        Ok(())
    }
}
fn test_single_extra(problem: &dyn problem::Testable, suppress_print: bool) -> Result<(), ()> {
    match problem.test_extra() {
        None => Ok(()),
        Some(Err(failures)) => {
            if !suppress_print {
                println!(
                    "{} of the extra solution's test did not pass.",
                    failures.len()
                );
                for failure in failures {
                    println!(
                        "\tFor test {}, got {} instead of {}",
                        failure.failed_index, failure.experimental_output, failure.expected_answer,
                    );
                }
                println!();
            }
            Err(())
        }
        _ => Ok(()),
    }
}

fn prompt_other_problems(problem_list: &[Box<dyn problem::Testable>]) {
    loop {
        let mut problem_number: Option<usize> = None;
        let mut response_buffer = String::new();
        while problem_number.is_none() {
            println!(
                "Would you like to run another problem (1-{})? \"OPT\" or Ctrl+C to quit",
                problem_list.len()
            );

            problem_number = match std::io::stdin().read_line(&mut response_buffer) {
                Ok(_) => {
                    if response_buffer.trim().eq_ignore_ascii_case("OPT") {
                        return;
                    }
                    response_buffer.trim().parse::<usize>().ok()
                }
                Err(error_message) => panic!("Could not response: {error_message}"),
            };

            if problem_number.is_none() {
                println!("Please enter a problem number (1-{})", problem_list.len());
            }
            if problem_number.is_some_and(|p| p < 1 || p > problem_list.len()) {
                println!("Please enter a solved problem (1-{})", problem_list.len());
                problem_number = None;
            }
        }

        let problem_number =
            problem_number.expect("I just validated this with the while loop above");
        let problem = problem_list[problem_number - 1].as_ref();
        run_single_problem(problem_number, problem);
    }
}
