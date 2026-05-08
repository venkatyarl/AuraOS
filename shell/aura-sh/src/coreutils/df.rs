use std::io;

pub fn run(_args: &[String]) -> io::Result<i32> {
    println!("Filesystem     Size  Used Avail Use% Mounted on");
    println!("/dev/root      100G   50G   50G  50% /");
    Ok(0)
}
