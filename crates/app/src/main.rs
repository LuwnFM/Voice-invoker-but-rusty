#![forbid(unsafe_code)]

use cera_core::command::Interpreter;
use std::io::{self, BufRead};

fn main() -> io::Result<()> {
    println!("Cera — text preview only. No microphone or game input.");
    let parser = Interpreter::default();
    for line in io::stdin().lock().lines() {
        let line = line?;
        println!("{:?}", parser.parse_final(&line));
    }
    Ok(())
}
