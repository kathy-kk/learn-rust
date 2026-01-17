use std::io;
use robot::utils::{Message};


mod commandAdaptor;

mod toyRobotSimulation;

fn print(result: Result<Message, &str>) {
    match result {
        Ok(m) => println!("message!!! {}", m),
        Err(e) => println!("error {}", e),
    }
}

fn main() {
    println!("Toy Robot Simulator is now ready for commands!");
    
    let toy_robot_simulation = toyRobotSimulation::ToyRobotSimulation::new();
    let mut command_adaptor = commandAdaptor::CommandAdaptor::new(toy_robot_simulation);

    loop {
    let mut rl = String::new();
  
    io::stdin()
       .read_line(&mut rl)
       .expect("Failed to read");
    let trimed_rl = rl.trim_end();
    let command_result = commandAdaptor::process_command(trimed_rl);
    match command_result {
        Ok(m) => command_adaptor.process_message(m),
        Err(e) => { println!("error {}", e); }
    }

    
    }

}
