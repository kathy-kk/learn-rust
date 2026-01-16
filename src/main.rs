use std::io;
use robot::utils::{Message};


mod commandAdaptor;

fn print(result: Result<Message, &str>) {
    match result {
        Ok(m) => println!("message!!! {}", m),
        Err(e) => println!("error {}", e),
    }
}

fn main() {
    println!("Toy Robot Simulator is now ready for commands!");
    
    // let toy_robot_simulation = ToyRobotSimulation::new();

    loop {
    let mut rl = String::new();
    io::stdin()
       .read_line(&mut rl)
       .expect("Failed to read");
    let trimed_rl = rl.trim_end();
    print(commandAdaptor::process_command(trimed_rl));
    }

}
