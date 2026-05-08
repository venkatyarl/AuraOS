use std::io;
use std::path::Path;

fn walk(dir: &Path) -> io::Result<()> {
    if dir.is_dir() {
        for entry in std::fs::read_dir(dir)? {
            let entry = entry?;
            let path = entry.path();
            println!("{}", path.display());
            if path.is_dir() { walk(&path)?; }
        }
    }
    Ok(())
}

pub fn run(args: &[String]) -> io::Result<i32> {
    let path = args.first().map(|s| s.as_str()).unwrap_or(".");
    walk(Path::new(path))?;
    Ok(0)
}
