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
            Orientation::WEST => write!(f, "West"),
        }
    }
}

impl Orientation {
    pub fn forward_movement(&self) -> Coordinate {
        match self {
            Orientation::NORTH => Coordinate { x: 0, y: 1 },
            Orientation::EAST => Coordinate { x: 1, y: 0 },
            Orientation::SOUTH => Coordinate { x: 0, y: -1 },
            Orientation::WEST => Coordinate { x: -1, y: 0 },
        }
    }

    pub fn from(ori_data: &Orientation) -> Self {
        match ori_data {
            Orientation::NORTH => Orientation::NORTH,
            Orientation::EAST => Orientation::EAST,
            Orientation::SOUTH => Orientation::SOUTH,
            Orientation::WEST => Orientation::WEST,
        }
    }
}

pub struct Coordinate {
    x: i32,
    y: i32,
}

pub fn left(orientation: &Orientation) -> Orientation {
    match orientation {
        Orientation::NORTH => Orientation::WEST,
        Orientation::EAST => Orientation::NORTH,
        Orientation::SOUTH => Orientation::EAST,
        Orientation::WEST => Orientation::SOUTH,
    }
}

pub fn right(orientation: &Orientation) -> Orientation {
    match orientation {
        Orientation::NORTH => Orientation::EAST,
        Orientation::EAST => Orientation::NORTH,
        Orientation::SOUTH => Orientation::WEST,
        Orientation::WEST => Orientation::NORTH,
    }
}

impl Coordinate {
    pub fn new(x: i32, y: i32) -> Self {
        Coordinate { x, y }
    }
    pub fn x(&self) -> i32 {
        self.x
    }
    pub fn y(&self) -> i32 {
        self.y
    }
}

pub struct Position {
    x: i32,
    y: i32,
    orientation: Orientation,
}

impl Position {
    pub fn new(x: i32, y: i32, orientation: Orientation) -> Self {
        Position { x, y, orientation }
    }

    pub fn x(&self) -> i32 {
        self.x
    }

    pub fn y(&self) -> i32 {
        self.y
    }
    pub fn orientation(&self) -> &Orientation {
        &self.orientation
    }
}

impl fmt::Display for Position {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "x:{} y:{} orientation:{}",
            self.x,
            self.y,
            self.orientation.to_string()
        )
    }
}

pub trait ToyRobot {
    fn get_robot(&self) -> &Option<Position>;
    fn place_robot(&mut self, position: Position);
    fn move_robot(&mut self);
    fn left(&mut self);
    fn right(&mut self);
    fn put_object(&mut self, x: i32, y: i32);
}

pub enum Message {
    Move,
    Left,
    Right,
    PlaceRobot(Position),
    PlaceObject(i32, i32),
    Report,
}

impl fmt::Display for Message {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Message::Move => write!(f, "Move"),
            Message::Left => write!(f, "Left"),
            Message::Right => write!(f, "Right"),
            Message::Report => write!(f, "Report"),
            Message::PlaceObject(x, y) => {
                write!(f, "PlaceObject {}, {}", x, y)
            }
            Message::PlaceRobot(position) => {
                write!(f, "PlaceRobot {}", position)
            }
        }
    }
}
