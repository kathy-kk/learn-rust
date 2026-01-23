use robot::utils::{Message, Orientation, Position, ToyRobot};

pub struct CommandAdaptor<T: ToyRobot> {
    toy_robot: T,
}

impl<T: ToyRobot> CommandAdaptor<T> {
    pub fn new(toy_robot: T) -> Self {
        Self { toy_robot }
    }

    pub fn process_message(&mut self, message: Message) {
        match message {
            Message::PlaceRobot(position) => self.toy_robot.place_robot(position),
            Message::Report => {
                if let Some(position) = self.toy_robot.get_robot() {
                    println!("{}", position);
                } else {
                    println!("Robot not placed");
                }
            }
            Message::Move => self.toy_robot.move_robot(),
            Message::Left => self.toy_robot.left(),
            Message::Right => self.toy_robot.right(),
            Message::PlaceObject(x, y) => self.toy_robot.put_object(x, y),
        }
    }
}

pub fn parse_orientation(ori_string: &str) -> Result<Orientation, &str> {
    match ori_string {
        "NORTH" => Ok(Orientation::NORTH),
        "EAST" => Ok(Orientation::EAST),
        "SOUTH" => Ok(Orientation::SOUTH),
        "WEST" => Ok(Orientation::WEST),
        _ => Err("invalid orientation"),
    }
}

pub fn process_command(command_string: &str) -> Result<Message, &str> {
    println!("process command is called!! {command_string}!!");

    let bytes: &[u8] = command_string.as_bytes();
    let mut command_it = bytes.iter();

    let mut cmd_data: Vec<u8> = Vec::new();
    let mut x_data: Vec<u8> = Vec::new();
    let mut y_data: Vec<u8> = Vec::new();
    let mut ori_data: Vec<u8> = Vec::new();

    while let Some(&element) = command_it.next() {
        if element == b' ' {
            break;
        }
        cmd_data.push(element);
    }

    while let Some(&element) = command_it.next() {
        if element == b',' {
            break;
        }
        x_data.push(element);
    }

    while let Some(&element) = command_it.next() {
        if element == b',' {
            break;
        }
        y_data.push(element);
    }

    while let Some(&element) = command_it.next() {
        ori_data.push(element);
    }

    let cmd_string = String::from_utf8(cmd_data).expect("error utf cmd data");
    match &cmd_string[..] {
        "MOVE" => Ok(Message::Move),
        "LEFT" => Ok(Message::Left),
        "RIGHT" => Ok(Message::Right),
        "REPORT" => Ok(Message::Report),
        "PLACE" => {
            let x_string = String::from_utf8(x_data).expect("error utf x data");
            let y_string = String::from_utf8(y_data).expect("error utf y data");
            let ori_string = String::from_utf8(ori_data).expect("invalid orientation");
            let position_result_tu = (
                x_string.parse::<i32>(),
                y_string.parse::<i32>(),
                parse_orientation(&ori_string[..]),
            );

            match position_result_tu {
                (Ok(x), Ok(y), Ok(orientation)) => {
                    let position = Position::new(x, y, orientation);
                    return Ok(Message::PlaceRobot(position));
                }
                _ => {
                    return Err("Invalid place robot command");
                }
            }
        }
        "PLACE_OBJECT" => {
            let x_string = String::from_utf8(x_data).expect("error utf x data");
            let y_string = String::from_utf8(y_data).expect("error utf y data");
            let coordinate_result_tu = (x_string.parse::<i32>(), y_string.parse::<i32>());

            match coordinate_result_tu {
                (Ok(x), Ok(y)) => {
                    return Ok(Message::PlaceObject(x, y));
                }
                _ => {
                    return Err("Invalid place object command");
                }
            }
        }
        _ => Err("invalid cmd"),
    }
}
