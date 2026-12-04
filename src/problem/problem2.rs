use crate::problem::{AutoTestable, OutputType, SolvableRequesite};

pub struct Problem2;

impl AutoTestable for Problem2 {
    fn build_main_tests() -> Vec<(super::Filename, OutputType)> {
        vec![("inputs/problem2test.txt", 16)]
    }

    fn build_extra_tests() -> Vec<(super::Filename, OutputType)> {
        vec![("inputs/problem2test.txt", 32)]
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
#[repr(u32)]
enum WaypointType {
    Red = 'r' as u32,
    Orange = 'o' as u32,
    Yellow = 'y' as u32,
    Green = 'g' as u32,
    Blue = 'b' as u32,
    Violet = 'v' as u32,
}

impl WaypointType {
    const TOTAL_WAYPOINTS: OutputType = 6;
    #[allow(dead_code)]
    pub fn char_value(&self) -> char {
        unsafe { char::from_u32_unchecked(*self as u32) }
    }
    pub fn from_input_char(input_char: char) -> WaypointType {
        match input_char.to_ascii_lowercase() {
            'r' => Self::Red,
            'o' => Self::Orange,
            'y' => Self::Yellow,
            'g' => Self::Green,
            'b' => Self::Blue,
            'v' => Self::Violet,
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
    pub fn distance_to(&self, waypont_to: WaypointType) -> OutputType {
        let curr_index = self.waypoint_index();
        let index_to = waypont_to.waypoint_index();

        let dist = (index_to - curr_index + Self::TOTAL_WAYPOINTS) % Self::TOTAL_WAYPOINTS;
        if dist == 0 {
            Self::TOTAL_WAYPOINTS
        } else {
            dist
        }
    }
    #[allow(dead_code)]
    pub fn next_waypoint_type(&self) -> WaypointType {
        match self {
            Self::Red => Self::Orange,
            Self::Orange => Self::Yellow,
            Self::Yellow => Self::Green,
            Self::Green => Self::Blue,
            Self::Blue => Self::Violet,
            Self::Violet => Self::Red,
        }
    }
}

impl SolvableRequesite for Problem2 {
    const TITLE: &str = "Fulminating Farmland";

    const MAIN_INPUT_FILENAME: &str = "inputs/problem2.txt";

    fn compute_main(input: Box<dyn Iterator<Item = String>>) -> i64 {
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

    fn format_main(answer: i64) -> String {
        format!("The robot will travel {answer} distance")
    }

    const EXTRA_INPUT_FILENAME: &str = "inputs/problem2.txt";

    fn compute_extra(input: Box<dyn Iterator<Item = String>>) -> Option<i64> {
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
