use std::{
    collections::{HashMap, HashSet},
    hash::Hash,
};

use crate::problem::{AutoTestable, Filename, OutputType, SolvableRequesite};

pub struct Problem7;
type CurrentProblem = Problem7;
const INPUT_FILENAME: Filename = "inputs/p7/input.txt";

impl AutoTestable for CurrentProblem {
    fn main_tests() -> impl IntoIterator<Item = (Filename, OutputType)> {
        vec![("inputs/p7/test.txt", 101850013797)]
    }

    fn extra_tests() -> impl IntoIterator<Item = (Filename, OutputType)> {
        Vec::new()
    }
}

impl SolvableRequesite for CurrentProblem {
    const TITLE: &str = "Lava Flows";

    const MAIN_INPUT_FILENAME: &str = INPUT_FILENAME;
    const EXTRA_INPUT_FILENAME: &str = Self::MAIN_INPUT_FILENAME;

    fn compute_main(input: Box<dyn Iterator<Item = String>>) -> OutputType {
        let (mut known_locations, mut remaining_directions) = build_directions(input);

        let location = solve_for_id(
            WaypointId("SHOVEL".into()),
            &mut known_locations,
            &mut remaining_directions,
        );
        location.unwrap().0 * 10000000 + location.unwrap().1
    }

    fn format_main(answer: OutputType) -> String {
        format!(
            "the shovel is located at {},{}",
            answer / 10000000,
            answer % 100000
        )
    }

    fn compute_extra(input: Box<dyn Iterator<Item = String>>) -> Option<OutputType> {
        let (mut known_locations, mut remaining_directions) = build_directions(input);

        let location = solve_for_id(
            WaypointId("X".into()),
            &mut known_locations,
            &mut remaining_directions,
        )?;
        Some(location.0 * 10000000 + location.1)
    }

    fn format_extra(answer: OutputType) -> String {
        format!(
            "the quantum uncertainty is located(?) at {},{}",
            answer / 10000000,
            answer % 100000
        )
    }
}

fn build_directions(
    input: Box<dyn Iterator<Item = String>>,
) -> (HashMap<WaypointId, Location>, Vec<(WaypointId, Direction)>) {
    let mut known_locations: HashMap<WaypointId, Location> = HashMap::new();
    let mut remaining_directions: Vec<(WaypointId, Direction)> = Vec::new();
    let mut colinear_directions: Vec<Vec<Option<WaypointId>>> = Vec::new();

    for line in input {
        if let Some((waypoint_id, location_string)) = line.split_once(" is at ") {
            known_locations.insert(
                WaypointId(waypoint_id.into()),
                Location::from_input(location_string),
            );
        } else if let Some((waypoint_id, waypoint_pair)) = line.split_once(" is between ") {
            if let Some((endpoint1, endpoint2)) = waypoint_pair.split_once(" and ") {
                colinear_directions.push(vec![
                    Some(WaypointId(endpoint1.into())),
                    Some(WaypointId(waypoint_id.into())),
                    Some(WaypointId(endpoint2.into())),
                ]);
            } else {
                unreachable!("valid isput given");
            }
        } else if let Some((waypoint_id, relative_command)) = line.split_once(" is ") {
            if let Some((relative_coords, relative_waypoint)) =
                relative_command.split_once(" from ")
            {
                if let Some((relative_x, relative_y)) = relative_coords.split_once(',') {
                    let relative_x: OutputType = relative_x.parse().expect("valid input given");
                    let relative_y: OutputType = relative_y.parse().expect("valid input given");
                    remaining_directions.push((
                        WaypointId(waypoint_id.into()),
                        Direction::Relative(
                            Offset(relative_x, relative_y),
                            WaypointId(relative_waypoint.into()),
                        ),
                    ));
                    remaining_directions.push((
                        WaypointId(relative_waypoint.into()),
                        Direction::Relative(
                            Offset(-relative_x, -relative_y),
                            WaypointId(waypoint_id.into()),
                        ),
                    ));
                }
            } else {
                unreachable!("invalid_input_given");
            }
        } else {
            unreachable!("invalid_input_given");
        }
    }

    let colinear_directions = coalesce_colinears(colinear_directions, &mut remaining_directions);
    for colinear_points in colinear_directions.iter() {
        for point in colinear_points.iter().flatten() {
            remaining_directions.push((
                point.clone(),
                Direction::ColinearPoints((None, colinear_points.clone())),
            ))
        }
    }

    (known_locations, remaining_directions)
}

fn coalesce_colinears(
    colinear_directions: Vec<Vec<Option<WaypointId>>>,
    remaining_directions: &mut Vec<(WaypointId, Direction)>,
) -> Vec<Vec<Option<WaypointId>>> {
    let mut skip_indexes: HashSet<usize> = HashSet::new();

    let mut new_directions: Vec<Vec<Option<WaypointId>>> = Vec::new();

    for (i, direction) in colinear_directions.iter().enumerate() {
        let mut direction = direction.clone();
        if skip_indexes.contains(&i) {
            continue;
        }
        for (j, other_direction) in colinear_directions.iter().enumerate().skip(i + 1) {
            if skip_indexes.contains(&j) {
                continue;
            }

            if try_merge_colinears(&mut direction, other_direction, remaining_directions) {
                skip_indexes.insert(j);
            }
        }

        new_directions.push(direction);
    }

    new_directions
}

fn try_merge_colinears(
    source_direction: &mut Vec<Option<WaypointId>>,
    other_direction: &[Option<WaypointId>],
    remaining_directions: &mut Vec<(WaypointId, Direction)>,
) -> bool {
    let mut match1source: Option<(usize, WaypointId)> = None;
    let mut match1other: Option<(usize, WaypointId)> = None;
    let mut match2source: Option<(usize, WaypointId)> = None;
    let mut match2other: Option<(usize, WaypointId)> = None;
    for (i, source_waypoint) in source_direction.iter().enumerate() {
        let source_waypoint = match source_waypoint {
            Some(source_waypoint) => source_waypoint,
            None => continue,
        };
        for (j, other_waypoint) in other_direction.iter().enumerate() {
            let other_waypoint = match other_waypoint {
                Some(other_waypoint) => other_waypoint,
                None => continue,
            };
            if source_waypoint == other_waypoint {
                if match1source.is_none() {
                    match1source = Some((i, source_waypoint.clone()));
                    match1other = Some((j, other_waypoint.clone()));
                } else if match2source.is_none() {
                    match2source = Some((i, source_waypoint.clone()));
                    match2other = Some((j, other_waypoint.clone()));
                    break;
                }
            }
        }
        if match2source.is_some() {
            break;
        }
    }

    if let Some(match1source) = match1source
        && let Some(mut match1other) = match1other
        && let Some(match2source) = match2source
        && let Some(mut match2other) = match2other
    {
        let mut other_direction = Vec::from(other_direction);
        if match1other.0 > match2other.0 {
            other_direction.reverse();
            match1other.0 = other_direction.len() - match1other.0 - 1;
            match2other.0 = other_direction.len() - match2other.0 - 1;
        };
        let mut match1other = (match1other.0 as isize, match1other.1);
        let mut match2other = (match2other.0 as isize, match2other.1);
        let mut match1source = (match1source.0 as isize, match1source.1);
        let mut match2source = (match2source.0 as isize, match2source.1);

        let source_match_range = match2source.0 - match1source.0;
        let other_match_range = match2other.0 - match1other.0;
        if source_match_range > other_match_range {
            assert!(source_match_range % other_match_range == 0);
        } else {
            assert!(other_match_range % source_match_range == 0);
        }

        let stretched_source = if source_match_range >= other_match_range {
            source_direction.clone()
        } else {
            let mut stretched_source: Vec<Option<WaypointId>> = Vec::new();

            for elem in source_direction.iter() {
                stretched_source.push(elem.clone());
                for _ in 1..(source_match_range / other_match_range) {
                    stretched_source.push(None);
                }
            }

            match1source.0 *= other_match_range / source_match_range;
            match2source.0 *= other_match_range / source_match_range;

            stretched_source
        };

        let stretched_other = if other_match_range >= source_match_range {
            other_direction.clone()
        } else {
            let mut stretched_other: Vec<Option<WaypointId>> = Vec::new();

            for elem in other_direction {
                stretched_other.push(elem.clone());
                for _ in 1..(other_match_range / source_match_range) {
                    stretched_other.push(None);
                }
            }

            match1other.0 *= source_match_range / other_match_range;
            match2other.0 *= source_match_range / other_match_range;

            stretched_other
        };

        if match1other.0 > match1source.0 {
            let mut new_colinear_set: Vec<Option<WaypointId>> = stretched_source;
            let extra_beginning_source_elems = (match1other.0 - match1source.0) as usize;

            for (other_index, elem) in stretched_other.into_iter().enumerate() {
                let joint_index = other_index + extra_beginning_source_elems;
                if new_colinear_set.len() <= joint_index {
                    new_colinear_set.push(elem)
                } else {
                    if new_colinear_set[joint_index].is_none() {
                        new_colinear_set[joint_index] = elem;
                    } else if new_colinear_set[joint_index] != elem {
                        remaining_directions.push((
                            elem.unwrap(),
                            Direction::Relative(
                                Offset(0, 0),
                                new_colinear_set[joint_index].clone().unwrap(),
                            ),
                        ));
                    }
                }
            }
            *source_direction = new_colinear_set;
        } else {
            let mut new_colinear_set: Vec<Option<WaypointId>> = stretched_other;
            let extra_beginning_other_elems = (match1source.0 - match1other.0) as usize;

            for (source_index, elem) in stretched_source.into_iter().enumerate() {
                let joint_index = source_index + extra_beginning_other_elems;
                if new_colinear_set.len() <= joint_index {
                    new_colinear_set.push(elem)
                } else {
                    if new_colinear_set[joint_index].is_none() {
                        new_colinear_set[joint_index] = elem;
                    } else if new_colinear_set[joint_index] != elem {
                        remaining_directions.push((
                            elem.unwrap(),
                            Direction::Relative(
                                Offset(0, 0),
                                new_colinear_set[joint_index].clone().unwrap(),
                            ),
                        ));
                    }
                }
            }
            *source_direction = new_colinear_set;
        }

        true
    } else {
        false
    }
}

fn solve_for_id(
    target_id: WaypointId,
    known_locations: &mut HashMap<WaypointId, Location>,
    remaining_directions: &mut Vec<(WaypointId, Direction)>,
) -> Option<Location> {
    while !known_locations.contains_key(&target_id) {
        let mut directions_to_remove: Vec<usize> = Vec::new();
        let mut directions_to_update: Vec<(usize, Direction)> = Vec::new();
        for (i, (waypoint_id, direction)) in remaining_directions.iter().enumerate() {
            if known_locations.contains_key(waypoint_id) {
                directions_to_remove.push(i);
                continue;
            }

            if let Some(location) = direction.try_apply(
                waypoint_id,
                known_locations,
                remaining_directions,
                &mut directions_to_update,
            ) {
                known_locations.insert(waypoint_id.clone(), location);
                directions_to_remove.push(i);
            }
        }

        if directions_to_remove.is_empty() && directions_to_update.is_empty() {
            return None;
        }

        for (index, direction) in directions_to_update.into_iter() {
            remaining_directions[index].1 = direction;
        }

        for &direction_index in directions_to_remove.iter().rev() {
            remaining_directions.remove(direction_index);
            println!("total_directions remaining: {}", remaining_directions.len());
        }
    }

    known_locations.get(&target_id).copied()
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Direction {
    Relative(Offset, WaypointId),
    ColinearPoints((Option<Offset>, Vec<Option<WaypointId>>)),
}

impl Direction {
    pub fn try_apply(
        &self,
        apply_for: &WaypointId,
        known_locations: &HashMap<WaypointId, Location>,
        other_directions: &[(WaypointId, Direction)],
        directions_to_update: &mut Vec<(usize, Direction)>,
    ) -> Option<Location> {
        match self {
            Self::Relative(offset, other_waypoint) => {
                if let Some(other_location) = known_locations.get(other_waypoint) {
                    Some(other_location.offset(offset))
                } else {
                    for (direction_index, (_, direction)) in other_directions.iter().enumerate() {
                        if let Direction::ColinearPoints((None, colinear_points)) = direction {
                            let mut apply_for_index: Option<usize> = None;
                            let mut other_index: Option<usize> = None;

                            for (colinear_index, colinear_point) in
                                colinear_points.iter().enumerate()
                            {
                                if let Some(colinear_point) = colinear_point {
                                    if colinear_point == apply_for {
                                        apply_for_index = Some(colinear_index);
                                    } else if colinear_point == other_waypoint {
                                        other_index = Some(colinear_index);
                                    }
                                }
                            }

                            if let Some(apply_for_index) = apply_for_index
                                && let Some(other_index) = other_index
                            {
                                let (lower_index, higher_index) = if apply_for_index < other_index {
                                    (apply_for_index, other_index)
                                } else {
                                    (other_index, apply_for_index)
                                };

                                let downscale_factor = (higher_index - lower_index) as OutputType;
                                assert!(offset.0 % downscale_factor == 0);
                                assert!(offset.1 % downscale_factor == 0);
                                let spacing = offset.down_scale(downscale_factor);
                                directions_to_update.push((
                                    direction_index,
                                    Direction::ColinearPoints((
                                        Some(spacing),
                                        colinear_points.clone(),
                                    )),
                                ));
                            }
                        }
                    }
                    None
                }
            }
            Self::ColinearPoints((point_offset, colinear_points)) => {
                let mut known_point1: Option<(usize, Location)> = None;
                let mut known_point2: Option<(usize, Location)> = None;
                let mut apply_for_index: Option<usize> = None;

                for (i, waypoint) in colinear_points.iter().enumerate() {
                    let waypoint = match waypoint {
                        Some(waypoint) => waypoint,
                        None => continue,
                    };
                    if waypoint == apply_for {
                        apply_for_index = Some(i);
                        continue;
                    }
                    if let Some(location) = known_locations.get(waypoint) {
                        if known_point1.is_none() {
                            known_point1 = Some((i, *location));
                        } else if known_point2.is_none() {
                            known_point2 = Some((i, *location));
                        }
                    }
                }

                let apply_for_index = apply_for_index.unwrap();
                if let Some((spacing1, location1)) = known_point1
                    && let Some((spacing2, location2)) = known_point2
                {
                    let delta_x = location2.0 - location1.0;
                    let delta_y = location2.1 - location1.1;
                    let spacing = (spacing2 - spacing1) as OutputType;
                    assert!(delta_x % spacing == 0);
                    assert!(delta_y % spacing == 0);

                    let delta_x = delta_x / spacing;
                    let delta_y = delta_y / spacing;

                    let scalar = apply_for_index as OutputType - spacing1 as OutputType;

                    Some(location1.offset(&Offset(delta_x * scalar, delta_y * scalar)))
                } else if let Some((known_index, known_location)) = known_point1
                    && let Some(point_offset) = point_offset
                {
                    let apply_to_offset = point_offset
                        .scale(apply_for_index as OutputType - known_index as OutputType);
                    Some(known_location.offset(&apply_to_offset))
                } else {
                    None
                }
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct WaypointId(String);
#[derive(Debug, Copy, Clone)]
struct Location(OutputType, OutputType);
impl Location {
    pub fn from_input(input: &str) -> Self {
        if let Some((x, y)) = input.split_once(',') {
            Location(
                x.parse().expect("valid input given"),
                y.parse().expect("valid input given"),
            )
        } else {
            unreachable!("valid input given");
        }
    }

    pub fn offset(mut self, offset: &Offset) -> Self {
        self.0 += offset.0;
        self.1 += offset.1;
        self
    }
}
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
struct Offset(OutputType, OutputType);
impl Offset {
    pub fn scale(mut self, factor: OutputType) -> Self {
        self.0 *= factor;
        self.1 *= factor;
        self
    }
    pub fn down_scale(mut self, factor: OutputType) -> Self {
        self.0 /= factor;
        self.1 /= factor;
        self
    }
}
