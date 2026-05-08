use std::fs;
use std::io::{self, Read};

pub fn run(args: &[String]) -> io::Result<i32> {
    if args.is_empty() {
        let mut buf = String::new();
        io::stdin().read_to_string(&mut buf)?;
        print!("{}", buf);
        return Ok(0);
    }
    for path in args {
        let contents = fs::read_to_string(path)?;
        print!("{}", contents);
    }
    Ok(0)
}
