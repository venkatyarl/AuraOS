use std::fs;
use std::io;
use std::os::unix::fs::PermissionsExt;

pub fn run(args: &[String]) -> io::Result<i32> {
    if args.len() < 2 { eprintln!("chmod: missing operand"); return Ok(1); }
    let mode = u32::from_str_radix(&args[0], 8).unwrap_or(0o644);
    let path = &args[1];
    let perms = std::fs::Permissions::from_mode(mode);
    fs::set_permissions(path, perms)?;
    Ok(0)
}
