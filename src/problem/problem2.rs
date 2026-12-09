use crate::problem::{AutoTestable, Filename, OutputType, SolvableRequesite};

pub struct Problem2;
type CurrentProblem = Problem2;
const INPUT_FILENAME: Filename = "inputs/p2/input.txt";

impl AutoTestable for CurrentProblem {
    fn main_tests() -> impl IntoIterator<Item = (Filename, OutputType)> {
        vec![
            ("inputs/p2/test1.txt", 16),
            ("inputs/p2/test2.txt", 11),
            ("inputs/p2/test3.txt", 30),
            ("inputs/p2/test4.txt", 35),
        ]
    }

    fn extra_tests() -> impl IntoIterator<Item = (Filename, OutputType)> {
        vec![
            ("inputs/p2/test5.txt", 32),
            ("inputs/p2/test6.txt", 33),
            ("inputs/p2/test7.txt", 55),
            ("inputs/p2/test8.txt", 103),
        ]
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
#[repr(u8)]
#[allow(clippy::char_lit_as_u8)]
enum WaypointType {
    Red = 'r' as u8,
    Orange = 'o' as u8,
    Yellow = 'y' as u8,
    Green = 'g' as u8,
    Blue = 'b' as u8,
    Violet = 'v' as u8,
}

impl WaypointType {
    const TOTAL_WAYPOINTS: OutputType = 6;
    pub fn from_input_char(input_char: char) -> Self {
        let input_char = input_char.to_ascii_lowercase();
        match input_char {
            // SAFETY: these are the defined backing values of each variant
            'r' | 'o' | 'y' | 'g' | 'b' | 'v' => unsafe {
                std::mem::transmute::<u8, Self>(input_char as u8)
            },
            _ => panic!(),
        }
    }

    pub fn waypoint_index(&self) -> OutputType {
        match self {
            Self::Red => 0,
            Self::Orange => 1,
            Self::Yellow => 2,
            Self::Green => 3,
            Self::Blue => 4,
            Self::Violet => 5,
        }
    }
    pub fn distance_to(&self, waypont_to: Self) -> OutputType {
        let curr_index = self.waypoint_index();
        let index_to = waypont_to.waypoint_index();

        let dist = (index_to - curr_index + Self::TOTAL_WAYPOINTS) % Self::TOTAL_WAYPOINTS;
        if dist == 0 {
            Self::TOTAL_WAYPOINTS
        } else {
            dist
        }
    }
}

impl SolvableRequesite for CurrentProblem {
    const TITLE: &str = "Fulminating Farmland";
    const MAIN_INPUT_FILENAME: &str = INPUT_FILENAME;
    const EXTRA_INPUT_FILENAME: &str = Self::MAIN_INPUT_FILENAME;

    fn compute_main(input: Box<dyn Iterator<Item = String>>) -> OutputType {
        let mut current_waypoint = WaypointType::Red;
        let mut distance_traveled = 0;

        for line in input {
            for next_waypoint in line.chars().map(WaypointType::from_input_char) {
                distance_traveled += current_waypoint.distance_to(next_waypoint);
                current_waypoint = next_waypoint;
            }
        }
        distance_traveled
    }

    fn format_main(answer: OutputType) -> String {
        format!("The robot will travel {answer} distance")
    }

    fn compute_extra(input: Box<dyn Iterator<Item = String>>) -> Option<OutputType> {
        let mut totals = [0 as OutputType; WaypointType::TOTAL_WAYPOINTS as usize];
        for line in input {
            for next_waypoint in line.chars().map(WaypointType::from_input_char) {
                totals[next_waypoint.waypoint_index() as usize] += 1;
            }
        }

        let mut total_dist = 0;
        let mut last_encountered_waypoint = WaypointType::Red;

        for waypoint in [
            WaypointType::Red,
            WaypointType::Violet,
            WaypointType::Blue,
            WaypointType::Green,
            WaypointType::Yellow,
            WaypointType::Orange,
        ] {
            let waypoint_total = totals[waypoint.waypoint_index() as usize];
            if waypoint_total == 0 {
                continue;
            }
            total_dist += last_encountered_waypoint.distance_to(waypoint);
            total_dist += WaypointType::TOTAL_WAYPOINTS * (waypoint_total - 1);
            last_encountered_waypoint = waypoint;
        }
        Some(total_dist)
    }

    fn format_extra(answer: OutputType) -> String {
        format!("The longest path you can make by rearranging waypoints is {answer}")
    }
}
