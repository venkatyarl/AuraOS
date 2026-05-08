use std::fs;
use std::io;

pub fn run(args: &[String]) -> io::Result<i32> {
    if args.len() < 2 { eprintln!("mv: missing operand"); return Ok(1); }
    fs::rename(&args[0], &args[1])?;
    Ok(0)
}
