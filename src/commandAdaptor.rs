mod commandAdaptor {
}


pub fn processCommand(commandString: &str) {
    println!("process command is called!! {commandString}!!");
  
    match commandString {
      "MOVE" => println!("move"),
      "LEFT" => println!("left"),
      "RIGHT" => println!("right"),
      "REPORT" => println!("report"),
      _ => println!("Unknown command: {}", commandString),
    }
    
}


