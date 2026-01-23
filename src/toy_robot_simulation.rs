use robot::utils::{Coordinate, Orientation, Position, ToyRobot};

pub struct ToyRobotSimulation {
    table_size_x: i32,
    table_size_y: i32,
    robot: Option<Position>,
    objects: Vec<Coordinate>,
}

const DEFAULT_TABLE_SIZE: u8 = 5;

impl ToyRobot for ToyRobotSimulation {
    fn place_robot(&mut self, position: Position) {
        if self.is_position_valid(position.x(), position.y()) {
            self.robot = Some(position);
        }
    }

    fn get_robot(&self) -> &Option<Position> {
        &self.robot
    }

    fn left(&mut self) {
        if let Some(position) = &self.robot {
            let orientation_borrowed: &Orientation = position.orientation();
            let new_orientation = robot::utils::left(orientation_borrowed);
            let new_position = Position::new(position.x(), position.y(), new_orientation);
            let new_robot = Some(new_position);
            self.robot = new_robot;
        } else {
            println!("robot not placed yet");
        }
    }

    fn right(&mut self) {
        if let Some(position) = &self.robot {
            let orientation_borrowed: &Orientation = position.orientation();
            let new_orientation = robot::utils::right(orientation_borrowed);
            let new_position = Position::new(position.x(), position.y(), new_orientation);
            let new_robot = Some(new_position);
            self.robot = new_robot;
        } else {
            println!("robot not placed yet");
        }
    }

    fn put_object(&mut self, x: i32, y: i32) {
        if self.is_position_valid(x, y) {
            self.objects.push(Coordinate::new(x, y));
        }
    }

    fn move_robot(&mut self) {
        if let Some(position) = &self.robot {
            let forward_mov: Coordinate = position.orientation().forward_movement();
            let new_x = position.x() + forward_mov.x();
            let new_y = position.y() + forward_mov.y();
            let new_orientation: Orientation = Orientation::from(position.orientation());
            let new_position = Position::new(new_x, new_y, new_orientation);
            if self.is_position_valid(new_position.x(), new_position.y()) {
                self.robot = Some(new_position);
            } else {
                println!("cannot move robot");
            }
        } else {
            println!("place toy robot")
        }
    }
}

impl ToyRobotSimulation {
    pub fn new() -> Self {
        ToyRobotSimulation {
            table_size_x: DEFAULT_TABLE_SIZE as i32,
            table_size_y: DEFAULT_TABLE_SIZE as i32,
            robot: None,
            objects: Vec::new(),
        }
    }

    fn is_position_valid(&self, x: i32, y: i32) -> bool {
        let x_in_range = x >= 0 && x < self.table_size_x;
        let y_in_range = y >= 0 && y < self.table_size_y;
        let object_in_position = self
            .objects
            .iter()
            .find(|&obj| obj.x() == x && obj.y() == y);
        let found_object_in_position: bool;
        match object_in_position {
            Some(_) => {
                found_object_in_position = true;
            }
            None => {
                found_object_in_position = false;
            }
        }

        return x_in_range && y_in_range && !found_object_in_position;
    }
}
