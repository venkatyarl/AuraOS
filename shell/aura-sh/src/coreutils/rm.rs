use std::fs;
use std::io;

pub fn run(args: &[String]) -> io::Result<i32> {
    let mut recursive = false;
    let mut targets: Vec<&str> = Vec::new();
    for arg in args {
        match arg.as_str() {
            "-r" | "-rf" => recursive = true,
            _ => targets.push(arg),
        }
    }
    if targets.is_empty() { eprintln!("rm: missing operand"); return Ok(1); }
    for t in targets {
        let path = std::path::Path::new(t);
        if path.is_dir() && recursive {
            fs::remove_dir_all(t)?;
        } else {
            fs::remove_file(t)?;
        }
    }
    Ok(0)
}
