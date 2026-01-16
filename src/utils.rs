use std::fmt;

pub enum Orientation {
  NORTH,
  EAST,
  SOUTH,
  WEST,
}


pub struct Position {
    x: i32,
    y: i32,
    orientation: Orientation,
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

pub trait ToyRobot {
    fn get_robot(&self) -> &Position;
    fn place_robot(&mut self, position: &Position);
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
                println!("x: {}", position.x);
                println!("y: {}", position.y);
                write!(f, "PlaceRobot")
            }
        }
    }
}