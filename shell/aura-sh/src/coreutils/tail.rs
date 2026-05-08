use std::fs;
use std::io;

pub fn run(args: &[String]) -> io::Result<i32> {
    let mut n = 10usize;
    let mut files: Vec<&str> = Vec::new();
    let mut i = 0;
    while i < args.len() {
        if args[i] == "-n" && i + 1 < args.len() {
            n = args[i + 1].parse().unwrap_or(10);
            i += 2;
        } else { files.push(&args[i]); i += 1; }
    }
    if files.is_empty() { return Ok(0); }
    for f in files {
        let contents = fs::read_to_string(f)?;
        let lines: Vec<_> = contents.lines().collect();
        let start = lines.len().saturating_sub(n);
        for line in &lines[start..] { println!("{}", line); }
    }
    Ok(0)
}
