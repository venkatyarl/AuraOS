use std::fs;
use std::io;

pub fn run(args: &[String]) -> io::Result<i32> {
    if args.is_empty() { eprintln!("grep: missing pattern"); return Ok(1); }
    let pattern = &args[0];
    let files = &args[1..];
    if files.is_empty() { return Ok(0); }
    let mut found = false;
    for f in files {
        let contents = fs::read_to_string(f)?;
        for line in contents.lines() {
            if line.contains(pattern) { println!("{}", line); found = true; }
        }
    }
    Ok(if found { 0 } else { 1 })
}
