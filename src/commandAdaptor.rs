use robot::utils::{Message};


pub fn process_command(commandString: &str) -> Result<Message, &str> {
    println!("process command is called!! {commandString}!!");
 
      let bytes: &[u8] = commandString.as_bytes();
      let mut command_it = bytes.iter();

      let mut cmd_data: Vec<u8> = Vec::new();
      let mut x_data: Vec<u8> = Vec::new();
      let mut y_data: Vec<u8> = Vec::new();
      let mut ori_data: Vec<u8> = Vec::new();

      while let Some(&element) = command_it.next() {
        if element == b' ' { break; }
         cmd_data.push(element);
      }

      while let Some(&element) = command_it.next() {
        if element == b',' { break; }
         x_data.push(element);
      }

      while let Some(&element) = command_it.next() {
        if element == b',' { break; }
         y_data.push(element);
      }

      while let Some(&element) = command_it.next() {
         ori_data.push(element);
      }

      let cmd_string = String::from_utf8(cmd_data).expect("invalid cmd");
      match &cmd_string[..] {
      "MOVE" => Ok(Message::Move),
      "LEFT" => Ok(Message::Left),
      "RIGHT" => Ok(Message::Right),
      "REPORT" => Ok(Message::Report),
      "PLACE" => {
         let x_string = String::from_utf8(x_data).expect("invalid x");
         let y_string = String::from_utf8(y_data).expect("invalid y");
         let ori_string = String::from_utf8(ori_data).expect("invalid orientation");
         println!("x:{}", x_string);
         println!("y:{}", y_string);
         println!("orientation:{}", ori_string);

         Err("message")
      }
      _ => {
        Err("invalid cmd")
      },
    }
}


