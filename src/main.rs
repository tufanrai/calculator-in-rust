// Simple calculator
use std::io::{self, Write};
extern crate meval;

fn main() {
    println!("calculation in use, type :q to stop the calculation");
    loop {
        print!("> ");
        io::stdout().flush().unwrap();

        let mut inp_operation = String::new();
        if io::stdin().read_line(&mut inp_operation).is_err() {
            println!("Unable to read the line");
            continue;
        };

        let operation: String = inp_operation.trim().parse().expect("Unable to convert");

        if operation == ":q" {
            break;
        }

        if operation.is_empty() {
            continue;
        }

        match meval::eval_str(format!("{operation}")) {
            Ok(num) => println!("{}", num),
            Err(e) => println!("Error: {}", e),
        };
    }
}
