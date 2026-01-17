use std::fmt;

pub enum Orientation {
  NORTH,
  EAST,
  SOUTH,
  WEST,
}

impl fmt::Display for Orientation {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Orientation::NORTH => write!(f, "North"),
            Orientation::EAST => write!(f, "East"),
            Orientation::SOUTH => write!(f, "South"),
            Orientation::WEST => write!(f, "West")
        }
    }
}


pub struct Position {
   pub x: i32,
   pub y: i32,
   pub orientation: Orientation,
}

impl Position {
    pub fn new (x: i32, y: i32, orientation: Orientation) -> Self {
      Position {
        x,
        y,
        orientation,
      }
    }
}

impl fmt::Display for Position {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
      write!(f, "x:{} y:{} orientation:{}", self.x, self.y, self.orientation.to_string())
    }
}

pub trait ToyRobot {
    fn get_robot(&self) -> &Option<Position>;
    fn place_robot(&mut self, position: Position);
}

pub enum Message {
    Move,
    Left,
    Right,
    PlaceRobot(Position),
    Report,
}

impl fmt::Display for Message {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Message::Move => write!(f, "Move"),
            Message::Left => write!(f, "Left"),
            Message::Right => write!(f, "Right"),
            Message::Report => write!(f, "Report"),
            Message::PlaceRobot(position) =>  {
                write!(f, "PlaceRobot {}", position)

            }
        }
    }
}