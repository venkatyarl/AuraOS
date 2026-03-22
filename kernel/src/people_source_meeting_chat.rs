extern crate alloc;
use alloc::string::String;
use alloc::vec::Vec;

#[no_mangle]
pub extern "C" fn rust_start() -> i32 {
    0
}

struct Person {
    name: String,
    age: u8,
    interests: Vec<String>,
}

impl Person {
    pub fn new(name: &str, age: u8) -> Self {
        Person {
            name: String::from(name),
            age,
            interests: Vec::new(),
        }
    }

    pub fn add_interest(&mut self, interest: &str) {
        self.interests.push(String::from(interest));
    }

    pub fn get_name(&self) -> &str {
        &self.name
    }

    pub fn get_age(&self) -> u8 {
        self.age
    }

    pub fn list_interests(&self) -> Vec<&str> {
        self.interests.iter().map(|i| i.as_str()).collect()
    }
}

struct ChatRoom {
    participants: Vec<Person>,
}

impl ChatRoom {
    pub fn new() -> Self {
        ChatRoom {
            participants: Vec::new(),
        }
    }

    pub fn add_participant(&mut self, person: Person) {
        self.participants.push(person);
    }

    pub fn get_participants(&self) -> Vec<&Person> {
        self.participants.iter().collect()
    }

    pub fn find_person_by_name(&self, name: &str) -> Option<&Person> {
        self.participants.iter().find(|p| p.get_name() == name)
    }
}