use std::fs;
use std::io;

pub fn run(args: &[String]) -> io::Result<i32> {
    if args.len() < 2 { eprintln!("cp: missing operand"); return Ok(1); }
    let src = &args[0];
    let dst = &args[1];
    fs::copy(src, dst)?;
    Ok(0)
}
