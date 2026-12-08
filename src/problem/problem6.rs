use std::{array::IntoIter, collections::HashMap};

use crate::problem::{AutoTestable, Filename, OutputType, SolvableRequesite};

pub struct Problem6;
type CurrentProblem = Problem6;

impl AutoTestable for CurrentProblem {
    fn main_tests() -> impl IntoIterator<Item = (Filename, OutputType)> {
        vec![("inputs/p6/test.txt", 6)]
    }

    fn extra_tests() -> impl IntoIterator<Item = (Filename, OutputType)> {
        vec![("inputs/p6/extra_test.txt", 12022)]
    }
}

impl SolvableRequesite for CurrentProblem {
    const TITLE: &str = "Obscured Airfield";

    const MAIN_INPUT_FILENAME: &str = "inputs/p6/input.txt";
    const EXTRA_INPUT_FILENAME: &str = "inputs/p6/extra_input.txt";

    fn compute_main(input: Box<dyn Iterator<Item = String>>) -> OutputType {
        let grid = build_grid(input);
        grid.grid[grid.grid.len() / 2][grid.grid[0].len() / 2].unwrap()
    }

    fn format_main(answer: OutputType) -> String {
        format!("{answer} is the ID of the light in the center of the grid")
    }

    fn compute_extra(mut input: Box<dyn Iterator<Item = String>>) -> Option<OutputType> {
        let extra_line = input.next().expect("valid input give");
        let mut extra_pieces = extra_line.split(" ");

        let target_id: OutputType = extra_pieces
            .next()
            .expect("valid input given")
            .parse()
            .expect("vlaid input given");
        let one_real_vec = Vector(
            extra_pieces
                .next()
                .expect("valid input given")
                .parse()
                .expect("valid input give"),
            extra_pieces
                .next()
                .expect("valid input given")
                .parse()
                .expect("valid input given"),
        );

        let two_real_vec = Vector(
            extra_pieces
                .next()
                .expect("valid input given")
                .parse()
                .expect("valid input give"),
            extra_pieces
                .next()
                .expect("valid input given")
                .parse()
                .expect("valid input given"),
        );

        let three_real_vec = Vector(
            extra_pieces
                .next()
                .expect("valid input given")
                .parse()
                .expect("valid input give"),
            extra_pieces
                .next()
                .expect("valid input given")
                .parse()
                .expect("valid input given"),
        );

        let grid = build_grid(input);
        let mut one_grid_pos = Position(0, 0);
        let mut two_grid_pos = Position(0, 0);
        let mut three_grid_pos = Position(0, 0);
        let mut answer_grid_pos = Position(0, 0);
        for (r, row) in grid.grid.iter().enumerate() {
            for (c, &light) in row.iter().enumerate() {
                if light == Some(1) {
                    one_grid_pos = Position(r as isize, c as isize);
                } else if light == Some(2) {
                    two_grid_pos = Position(r as isize, c as isize);
                } else if light == Some(3) {
                    three_grid_pos = Position(r as isize, c as isize);
                } else if light == Some(target_id) {
                    answer_grid_pos = Position(r as isize, c as isize);
                }
            }
        }

        let one_grid_vec = Vector::from(one_grid_pos);
        let two_grid_vec = Vector::from(two_grid_pos);
        let three_grid_vec = Vector::from(three_grid_pos);

        let transform = |vector: Vector| -> Vector {
            vector
                .subtract(one_grid_vec)
                .apply_matrix(
                    Matrix(
                        two_grid_vec.subtract(one_grid_vec),
                        three_grid_vec.subtract(one_grid_vec),
                    )
                    .inv(),
                )
                .apply_matrix(Matrix(
                    two_real_vec.subtract(one_real_vec),
                    three_real_vec.subtract(one_real_vec),
                ))
                .add(one_real_vec)
        };

        let answer_real_vec = transform(Vector::from(answer_grid_pos));
        Some((answer_real_vec.0 * 1000. + answer_real_vec.1) as OutputType)
    }

    fn format_extra(answer: OutputType) -> String {
        format!("The target light is at {},{}.", answer / 1000, answer % 100)
    }
}

fn build_grid(input: Box<dyn Iterator<Item = String>>) -> LightGrid {
    let mut connection_map = ConnectionMap::new();
    for line in input {
        let (light1, connected_lights) = line.split_once('-').expect("valid input given");
        for connected_light in connected_lights.split(',') {
            connection_map.add_connection(
                light1.parse().expect("valid input given"),
                connected_light.parse().expect("valid input given"),
            );
        }
    }

    let mut grid = LightGrid::new();

    while !connection_map.is_empty() {
        let mut placed_connections: Vec<(OutputType, OutputType)> = Vec::new();

        for &light1 in connection_map.one_map.keys() {
            for &light2 in connection_map.one_map.get(&light1).unwrap() {
                if grid.try_place_connection(light1, light2, &connection_map) {
                    placed_connections.push((light1, light2));
                }
            }
        }

        if placed_connections.is_empty() {
            break;
        } else {
            for (light1, light2) in placed_connections {
                connection_map.remove_connection(light1, light2);
            }
        }
    }
    grid
}

struct ConnectionMap {
    pub one_map: HashMap<OutputType, Vec<OutputType>>,
    two_map: HashMap<OutputType, Vec<OutputType>>,
}

impl ConnectionMap {
    pub fn new() -> Self {
        ConnectionMap {
            one_map: HashMap::new(),
            two_map: HashMap::new(),
        }
    }

    pub fn has_connection(&self, light1: &OutputType, light2: &OutputType) -> bool {
        self.one_map
            .get(light1)
            .is_some_and(|neighbors| neighbors.contains(light2))
    }

    pub fn is_empty(&self) -> bool {
        self.one_map.is_empty()
    }

    pub fn has_two_connection(&self, light1: &OutputType, light2: &OutputType) -> bool {
        self.two_map
            .get(light1)
            .is_some_and(|neighbors| neighbors.contains(light2))
    }

    pub fn add_connection(&mut self, light1: OutputType, light2: OutputType) {
        if self
            .one_map
            .get(&light1)
            .is_some_and(|neighbors| neighbors.contains(&light2))
        {
            return;
        }

        self.connect_one_direction(light1, light2);
        self.connect_one_direction(light2, light1);
    }
    fn connect_one_direction(&mut self, light_from: OutputType, light_to: OutputType) {
        if let Some(one_neighbors) = self.one_map.get_mut(&light_from) {
            one_neighbors.push(light_to)
        } else {
            self.one_map.insert(light_from, vec![light_to]);
        }

        if let Some(from_one_neighbors) = self.one_map.get(&light_from) {
            for one_neighbor in from_one_neighbors {
                if let Some(to_two_neighbors) = self.two_map.get_mut(one_neighbor) {
                    to_two_neighbors.push(light_to);
                } else {
                    self.two_map.insert(*one_neighbor, vec![light_to]);
                }
            }
        }

        if let Some(to_one_neighbors) = self.one_map.get(&light_to) {
            if let Some(from_two_neighbors) = self.two_map.get_mut(&light_from) {
                for &two_neighbor in to_one_neighbors {
                    from_two_neighbors.push(two_neighbor);
                }
            } else {
                self.two_map.insert(light_from, to_one_neighbors.clone());
            }
        }
    }

    pub fn remove_connection(&mut self, light1: OutputType, light2: OutputType) {
        assert_ne!(light1, light2);
        if self
            .one_map
            .get(&light1)
            .is_none_or(|one_map| !one_map.contains(&light2))
        {
            return;
        }

        self.disconnect_one_direction(light1, light2);
        self.disconnect_one_direction(light2, light1);
    }

    fn disconnect_one_direction(&mut self, light_from: OutputType, light_to: OutputType) {
        let one_map = self
            .one_map
            .get_mut(&light_to)
            .expect("remove_connection ensures this");
        fast_remove_elem(one_map, &light_from);
        if one_map.is_empty() {
            self.one_map.remove(&light_to);
        }

        let mut remove_map = false;
        if let Some(one_neighbors_from) = self.one_map.get(&light_from)
            && let Some(two_map_to) = self.two_map.get_mut(&light_to)
        {
            for one_neighbor in one_neighbors_from {
                fast_remove_elem(two_map_to, one_neighbor);
            }
            remove_map = two_map_to.is_empty();
        }
        if remove_map {
            self.two_map.remove(&light_to);
        }

        if let Some(two_neighbors_to) = self.one_map.get(&light_to) {
            for two_neighbor in two_neighbors_to {
                remove_map = false;
                if let Some(two_map) = self.two_map.get_mut(two_neighbor) {
                    fast_remove_elem(two_map, &light_from);
                    remove_map = two_map.is_empty();
                }
                if remove_map {
                    self.two_map.remove(two_neighbor);
                }
            }
        }
    }
}

fn fast_remove_elem<T: Eq>(vec: &mut Vec<T>, elem_to_remove: &T) -> bool {
    let mut found_elem = false;
    for i in 0..vec.len() {
        if &vec[i] == elem_to_remove {
            vec.swap_remove(i);
            found_elem = true;
            break;
        }
    }
    found_elem
}

struct LightGrid {
    pub grid: Vec<Vec<Option<OutputType>>>,
    origin_index: (usize, usize),
    light_positions: HashMap<OutputType, Position>,
}
impl LightGrid {
    pub fn new() -> Self {
        LightGrid {
            grid: Vec::new(),
            origin_index: (0, 0),
            light_positions: HashMap::new(),
        }
    }

    fn index_to_position(&self, index: (usize, usize)) -> Position {
        Position(
            index.0 as isize - self.origin_index.0 as isize,
            index.1 as isize - self.origin_index.1 as isize,
        )
    }
    fn position_to_index(&self, position: Position) -> Option<(usize, usize)> {
        let index0 = position.0 + self.origin_index.0 as isize;
        let index1 = position.1 + self.origin_index.1 as isize;
        if index0 < 0 || index1 < 0 {
            return None;
        }

        let index0 = index0 as usize;
        let index1 = index1 as usize;
        if index0 >= self.grid.len() || index1 >= self.grid[index0].len() {
            return None;
        }

        Some((index0, index1))
    }

    fn get_at_position(&self, position: Position) -> Option<&OutputType> {
        self.position_to_index(position)
            .and_then(|index| self.get_at_index(index))
    }
    fn get_at_index(&self, index: (usize, usize)) -> Option<&OutputType> {
        self.grid[index.0][index.1].as_ref()
    }

    fn set_at_position(&mut self, position: Position, value: Option<OutputType>) {
        if let Some(index) = self.position_to_index(position) {
            self.set_at_index(index, value);
        }
    }
    fn set_at_index(&mut self, index: (usize, usize), value: Option<OutputType>) {
        self.grid[index.0][index.1] = value;
        if let Some(light) = value {
            self.light_positions
                .insert(light, self.index_to_position(index));
        }

        if index.0 == 0 {
            self.grid.insert(0, vec![None; self.grid[0].len()]);
            self.origin_index.0 += 1;
        } else if index.0 == self.grid.len() - 1 {
            self.grid.push(vec![None; self.grid[0].len()]);
        }
        if index.1 == 0 {
            for grid_row in self.grid.iter_mut() {
                grid_row.insert(0, None);
            }
            self.origin_index.1 += 1;
        } else if index.1 == self.grid[0].len() - 1 {
            for grid_row in self.grid.iter_mut() {
                grid_row.push(None);
            }
        }
    }

    pub fn try_place_connection(
        &mut self,
        mut light1: OutputType,
        mut light2: OutputType,
        connection_map: &ConnectionMap,
    ) -> bool {
        if self.light_positions.is_empty() {
            self.grid.push(vec![None, None, None, None]);
            self.grid.push(vec![None, Some(light1), Some(light2), None]);
            self.grid.push(vec![None, None, None, None]);
            self.origin_index = (1, 1);
            self.light_positions.insert(light1, Position(0, 0));
            self.light_positions.insert(light2, Position(0, 1));
            return true;
        }

        let mut light1_pos = self.light_positions.get(&light1);
        let mut light2_pos = self.light_positions.get(&light2);
        if light1_pos.is_some() && light2_pos.is_some() {
            return true;
        }
        if light2_pos.is_some() && light1_pos.is_none() {
            std::mem::swap(&mut light1, &mut light2);
            std::mem::swap(&mut light1_pos, &mut light2_pos);
        }
        if light2_pos.is_none()
            && let Some(&light1_pos) = light1_pos
        {
            let mut avaialable_neighbors = 0;
            let mut last_checked_position = light1_pos;

            for neighbor_pos in light1_pos.neighbors() {
                if self.get_at_position(neighbor_pos).is_none() {
                    avaialable_neighbors += 1;
                    last_checked_position = neighbor_pos;

                    for two_neighbor_pos in neighbor_pos.neighbors() {
                        if let Some(&two_neighbor) = self.get_at_position(two_neighbor_pos)
                            && two_neighbor != light1
                            && two_neighbor != light2
                            && connection_map.has_connection(&two_neighbor, &light2)
                        {
                            self.set_at_position(neighbor_pos, Some(light2));
                            return true;
                        }
                    }
                }
            }
            if avaialable_neighbors == 1 {
                self.set_at_position(last_checked_position, Some(light2));
                return true;
            }
        }

        if light1_pos.is_none() && light2_pos.is_none() {
            // TODO this can probably be optimized by keeping a list of outstanding neighbors of placed lights
            for row in 0..self.grid.len() {
                for col in 0..self.grid[row].len() {
                    let light1_pos = self.index_to_position((row, col));
                    if self.get_at_position(light1_pos).is_some() {
                        continue;
                    }
                    for dir in Direction::iter() {
                        let light2_pos = light1_pos.offset(dir);
                        if self.get_at_position(light2_pos).is_some() {
                            continue;
                        }

                        for neighbor_dir in [dir.rotate_left(), dir.rotate_right()] {
                            if let Some(neighbor1) =
                                self.get_at_position(light1_pos.offset(neighbor_dir))
                                && let Some(neighbor2) =
                                    self.get_at_position(light2_pos.offset(neighbor_dir))
                                && connection_map.has_connection(&light1, neighbor1)
                                && connection_map.has_connection(&light2, neighbor2)
                                && connection_map.has_two_connection(&light1, neighbor2)
                                && connection_map.has_two_connection(&light2, neighbor1)
                            {
                                self.set_at_position(light1_pos, Some(light1));
                                self.set_at_position(light2_pos, Some(light2));
                                return true;
                            }
                        }
                    }
                }
            }
        }

        false
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Position(isize, isize);
impl Position {
    pub fn left(self) -> Self {
        Position(self.0, self.1 - 1)
    }
    pub fn right(self) -> Self {
        Position(self.0, self.1 + 1)
    }
    pub fn up(self) -> Self {
        Position(self.0 - 1, self.1)
    }
    pub fn down(self) -> Self {
        Position(self.0 + 1, self.1)
    }

    pub fn offset(self, direction: Direction) -> Self {
        match direction {
            Direction::Down => self.down(),
            Direction::Up => self.up(),
            Direction::Left => self.left(),
            Direction::Right => self.right(),
        }
    }

    pub fn neighbors(self) -> IntoIter<Self, 4> {
        [self.left(), self.right(), self.up(), self.down()].into_iter()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    pub fn rotate_right(self) -> Self {
        match self {
            Direction::Up => Direction::Right,
            Direction::Right => Direction::Down,
            Direction::Down => Direction::Left,
            Direction::Left => Direction::Up,
        }
    }
    pub fn rotate_left(self) -> Self {
        match self {
            Direction::Up => Direction::Left,
            Direction::Left => Direction::Down,
            Direction::Down => Direction::Right,
            Direction::Right => Direction::Up,
        }
    }

    #[allow(dead_code)]
    pub fn flip(self) -> Self {
        match self {
            Direction::Up => Direction::Down,
            Direction::Down => Direction::Up,
            Direction::Left => Direction::Right,
            Direction::Right => Direction::Left,
        }
    }

    pub fn iter() -> IntoIter<Direction, 4> {
        [
            Direction::Up,
            Direction::Down,
            Direction::Left,
            Direction::Right,
        ]
        .into_iter()
    }
}

type VecType = f64;
#[derive(Debug, Clone, Copy, PartialEq)]
struct Vector(VecType, VecType);
#[derive(Debug, Clone, Copy, PartialEq)]
struct Matrix(Vector, Vector);
impl Vector {
    pub fn from(position: Position) -> Vector {
        Vector(position.0 as VecType, position.1 as VecType)
    }
    pub fn add(self, other: Self) -> Self {
        Vector(self.0 + other.0, self.1 + other.1)
    }
    pub fn subtract(self, other: Self) -> Self {
        Vector(self.0 - other.0, self.1 - other.1)
    }

    pub fn apply_matrix(self, matrix: Matrix) -> Vector {
        Vector(
            matrix.0.0 * self.0 + matrix.1.0 * self.1,
            matrix.0.1 * self.0 + matrix.1.1 * self.1,
        )
    }
}
impl Matrix {
    pub fn determinant(&self) -> VecType {
        self.0.0 * self.1.1 - self.1.0 * self.0.1
    }
    pub fn inv(self) -> Self {
        let determinant = self.determinant();

        Matrix(
            Vector(self.1.1 / determinant, -self.0.1 / determinant),
            Vector(-self.1.0 / determinant, self.0.0 / determinant),
        )
    }
}
