use std::fs;
use std::io;

pub fn run(args: &[String]) -> io::Result<i32> {
    let path = args.first().map(|s| s.as_str()).unwrap_or(".");
    let mut total = 0u64;
    for entry in fs::read_dir(path)? {
        if let Ok(e) = entry {
            if let Ok(meta) = e.metadata() { total += meta.len(); }
        }
    }
    println!("{}\t{}", super::human_size(total), path);
    Ok(0)
}
