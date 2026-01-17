use robot::utils::{Position, ToyRobot};

pub struct ToyRobotSimulation {
  table_size_x: i32,
  table_size_y: i32,
  robot: Option<Position>,
}

const DEFAULT_TABLE_SIZE: u8 = 5;


impl ToyRobot for ToyRobotSimulation {
  fn place_robot(&mut self, position: Position) {
    if self.is_position_valid(&position) {
        self.robot = Some(position);
    }
  }

  fn get_robot(&self) -> &Option<Position> {
    &self.robot
  }
}

impl ToyRobotSimulation {
  pub fn new() -> Self {
    ToyRobotSimulation { table_size_x: DEFAULT_TABLE_SIZE as i32, table_size_y: DEFAULT_TABLE_SIZE as i32, robot: None  }
  }

  fn is_position_valid(&self, position: &Position) -> bool {

    let x_in_range = position.x >= 0 && position.x < self.table_size_x;
    let y_in_range = position.y >= 0 && position.y < self.table_size_y;
    return x_in_range && y_in_range
  }
}



