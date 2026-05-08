use std::fs;
use std::io;

pub fn run(args: &[String]) -> io::Result<i32> {
    let mut parents = false;
    let mut dirs: Vec<&str> = Vec::new();
    for arg in args {
        match arg.as_str() {
            "-p" => parents = true,
            _ => dirs.push(arg),
        }
    }
    if dirs.is_empty() { eprintln!("mkdir: missing operand"); return Ok(1); }
    for d in dirs {
        if parents { fs::create_dir_all(d)?; }
        else { fs::create_dir(d)?; }
    }
    Ok(0)
}
