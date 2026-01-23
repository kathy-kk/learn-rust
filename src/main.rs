use std::io;

mod command_adaptor;

mod toy_robot_simulation;

fn main() {
    println!("Toy Robot Simulator is now ready for commands!");

    let toy_robot_simulation = toy_robot_simulation::ToyRobotSimulation::new();
    let mut command_adaptor = command_adaptor::CommandAdaptor::new(toy_robot_simulation);

    loop {
        let mut rl = String::new();

        io::stdin().read_line(&mut rl).expect("Failed to read");
        let trimed_rl = rl.trim_end();
        let command_result = command_adaptor::process_command(trimed_rl);
        match command_result {
            Ok(m) => command_adaptor.process_message(m),
            Err(e) => {
                println!("error {}", e);
            }
        }
    }
}
