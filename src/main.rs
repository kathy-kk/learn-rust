
use std::io;

pub mod commandAdaptor;

fn main() {
    println!("Toy Robot Simulator is now ready for commands!");
  
    loop {
    let mut rl = String::new();
    io::stdin()
       .read_line(&mut rl)
       .expect("Failed to read");
    let trimedRl = rl.trim_end();
    commandAdaptor::processCommand(trimedRl);
    }

}
