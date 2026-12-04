mod problem;

fn main() {
    let problem_list = problem::get_all_problems();

    let mut problem_number: Option<usize> = None;
    let mut response_buffer = String::new();
    while problem_number.is_none() {
        println!(
            "Which problem would you like to run (1-{})?",
            problem_list.len()
        );

        problem_number = match std::io::stdin().read_line(&mut response_buffer) {
            Ok(_) => response_buffer.trim().parse::<usize>().ok(),
            Err(error_message) => panic!("Could not response: {error_message}"),
        };

        if problem_number.is_none() {
            println!("Please enter a problem number (1-{})", problem_list.len());
        }
        if problem_number.is_some_and(|p| p < 1 || p > problem_list.len()) {
            println!(
                "Please enter a solved problem number (1-{})",
                problem_list.len()
            );
            problem_number = None;
        }
    }

    let problem_number = problem_number.unwrap();
    let problem = &problem_list[problem_number - 1];
    println!("Day {problem_number} - {}", problem.title());
    println!();

    if let Err(failures) = problem.test_main() {
        println!(
            "{} of the main solution's test did not pass.",
            failures.len()
        );
        for (test_index, experimental_answer, expected_answer) in failures {
            println!(
                "\tFor test {}, got {experimental_answer} instead of {expected_answer}",
                test_index + 1
            );
        }
        println!();
        return;
    }

    let main_answer = problem.solve_main();
    println!("Main solution:");
    println!(" {}", (problem.format_main(main_answer)));
    println!();

    match problem.test_extra() {
        None => {
            println!("No extra solution exists yet");
            return;
        }
        Some(Err(failures)) => {
            println!(
                "{} of the extra solution's test did not pass.",
                failures.len()
            );
            for (test_index, experimental_answer, expected_answer) in failures {
                println!(
                    "\tFor test {}, got {experimental_answer} instead of {expected_answer}",
                    test_index + 1
                );
            }
            println!();
            return;
        }
        _ => {}
    }

    let extra_answer = problem.solve_extra()
        .expect("We should exit before this point due to a test failure if the extra answer isn't implemented");
    println!("Extra solution:");
    println!(" {}", problem.format_extra(extra_answer));
    println!();
}
