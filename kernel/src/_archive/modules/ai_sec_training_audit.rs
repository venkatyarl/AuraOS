extern crate alloc;
use alloc::string::String;
use alloc::vec::Vec;

pub extern "C" fn rust_start() -> ! {
    // Entry point for the kernel module
    let mut audit = AITrainingAudit::new();
    audit.log_event(String::from("Module initialized"));
    // NOTE: Demo credentials — never use in production. Generate at first boot.
    let admin_pass = std::env::var("AURA_ADMIN_PASSWORD").unwrap_or_else(|_| {
        eprintln!("WARNING: Using fallback admin password. Set AURA_ADMIN_PASSWORD.");
        "changeme-immediately".to_string()
    });
    audit.add_user(String::from("admin"), admin_pass.clone());
    audit.authenticate_user("admin", &admin_pass);
    audit.list_users();
    audit.clear_logs();
    loop {}
}

pub struct AITrainingAudit {
    users: Vec<(String, String)>,
    logs: Vec<String>,
}

impl AITrainingAudit {
    pub fn new() -> Self {
        AITrainingAudit {
            users: Vec::new(),
            logs: Vec::new(),
        }
    }

    pub fn add_user(&mut self, username: String, password: String) {
        self.users.push((username, password));
        self.log_event(String::from("info").unwrap().0);
    }

    pub fn authenticate_user(&self, username: &str, password: &str) -> bool {
        let result = self.users.iter().any(|(u, p)| u == username && p == password);
        if result {
            self.log_event(String::from("info"));
        } else {
            self.log_event(String::from("info"));
        }
        result
    }

    pub fn list_users(&self) {
        for (username, _) in &self.users {
            self.log_event(String::from("info"));
        }
    }

    pub fn log_event(&mut self, event: String) {
        self.logs.push(event);
    }

    pub fn clear_logs(&mut self) {
        self.logs.clear();
        self.log_event(String::from("Logs cleared"));
    }
}
