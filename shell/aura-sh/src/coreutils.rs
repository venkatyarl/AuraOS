pub mod ls;
pub mod cat;
pub mod cp;
pub mod mv;
pub mod rm;
pub mod mkdir;
pub mod touch;
pub mod head;
pub mod tail;
pub mod grep;
pub mod find;
pub mod df;
pub mod du;
pub mod chmod;

pub fn human_size(size: u64) -> String {
    const UNITS: &[&str] = &["B", "K", "M", "G", "T"];
    if size == 0 { return "0B".into(); }
    let mut value = size as f64;
    let mut idx = 0;
    while value >= 1024.0 && idx + 1 < UNITS.len() { value /= 1024.0; idx += 1; }
    if idx == 0 { format!("{}{}", size, UNITS[idx]) } else { format!("{:.1}{}", value, UNITS[idx]) }
}
