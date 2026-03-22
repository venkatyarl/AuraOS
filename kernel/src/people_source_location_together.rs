extern crate alloc;
use alloc::string::String;
use alloc::vec::Vec;

#[repr(C)]
pub struct Person {
    name: String,
    age: u32,
    location: String,
}

impl Person {
    pub fn new(name: &str, age: u32, location: &str) -> Self {
        Person {
            name: String::from(name),
            age,
            location: String::from(location),
        }
    }

    pub fn get_name(&self) -> &str {
        &self.name
    }

    pub fn set_name(&mut self, new_name: &str) {
        self.name = String::from(new_name);
    }

    pub fn get_age(&self) -> u32 {
        self.age
    }

    pub fn set_age(&mut self, new_age: u32) {
        self.age = new_age;
    }

    pub fn get_location(&self) -> &str {
        &self.location
    }

    pub fn set_location(&mut self, new_location: &str) {
        self.location = String::from(new_location);
    }
}

#[repr(C)]
pub struct PeopleSourceLocationTogether {
    people: Vec<Person>,
}

impl PeopleSourceLocationTogether {
    pub fn new() -> Self {
        PeopleSourceLocationTogether {
            people: Vec::new(),
        }
    }

    pub fn add_person(&mut self, person: Person) {
        self.people.push(person);
    }

    pub fn remove_person_by_name(&mut self, name: &str) {
        self.people.retain(|p| p.get_name() != name);
    }

    pub fn get_people_in_location(&self, location: &str) -> Vec<&Person> {
        self.people.iter().filter(|p| p.get_location() == location).collect()
    }

    pub fn count_people(&self) -> usize {
        self.people.len()
    }
}