use std::fs;
use std::io;
use std::path::Path;

pub fn run(args: &[String], cwd: &Path) -> io::Result<i32> {
    let mut long = false;
    let mut all = false;
    let mut paths: Vec<&str> = Vec::new();
    for arg in args {
        match arg.as_str() {
            "-l" | "-la" | "-al" => { long = true; all = arg.contains('a'); }
            "-a" => all = true,
            _ => paths.push(arg),
        }
    }
    if paths.is_empty() { paths.push("."); }
    for p in paths {
        let target = if Path::new(p).is_absolute() { Path::new(p).to_path_buf() } else { cwd.join(p) };
        let entries: Vec<_> = fs::read_dir(&target)?.filter_map(|e| e.ok()).collect();
        for entry in entries {
            let name = entry.file_name().to_string_lossy().into_owned();
            if !all && name.starts_with('.') { continue; }
            if long {
                let meta = entry.metadata()?;
                let size = super::human_size(meta.len());
                let is_dir = meta.is_dir();
                println!("{}{:>10}  {}", if is_dir { "d" } else { "-" }, size, name);
            } else {
                println!("{}", name);
            }
        }
    }
    Ok(0)
}
