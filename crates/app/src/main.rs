#![forbid(unsafe_code)]

use ada_core::{command::{AddressMode, Interpreter}, vocabulary::Vocabulary};
use std::{fs::File, io::{self, BufRead}, path::PathBuf};

fn main() -> io::Result<()> {
    let mut args = std::env::args_os().skip(1);
    let mut parser = Interpreter::default();
    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some("--check-words") => {
                let path = PathBuf::from(args.next().ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "expected words.txt path"))?);
                if args.next().is_some() {
                    return Err(io::Error::new(io::ErrorKind::InvalidInput, "unexpected argument"));
                }
                let words = Vocabulary::read(File::open(path)?)?;
                let missing = words.missing_required();
                println!("Vocabulary: {} entries; wake word Ada: {}", words.len(), words.contains("ада"));
                println!("Missing required words: {}", missing.len());
                for word in &missing {
                    println!("{word}");
                }
                return Ok(());
            }
            Some("--required-address") => parser.address = AddressMode::Required,
            Some("--grid") => {
                let size = args.next().and_then(|v| v.into_string().ok()).and_then(|v| v.parse::<u8>().ok());
                parser.grid_size = size.filter(|n| [3, 5, 7, 9].contains(n)).ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "grid must be 3, 5, 7 or 9"))?;
            }
            _ => return Err(io::Error::new(io::ErrorKind::InvalidInput, "unknown argument")),
        }
    }
    println!("Ada — text preview only. No microphone or game input.");
    for line in io::stdin().lock().lines() {
        let line = line?;
        println!("{:?}", parser.parse_final(&line));
    }
    Ok(())
}
