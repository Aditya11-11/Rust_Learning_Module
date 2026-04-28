use serde_json;
use serde::{Serialize, Deserialize};

// Defining a struct with Serialize trait
#[derive(Serialize, Deserialize, Debug)]
// #[allow(dead_code)]
pub struct Person {
	pub name: String,
	pub age: u8,
	pub height: f32,
	pub weight: f32,
}

impl Person {
    // #[allow(dead_code)]
    pub fn json_to_string(&self) -> String {
        serde_json::to_string(&self).unwrap()
    }
    pub fn string_to_person(json_string: &str) -> Person {
        serde_json::from_str(json_string).unwrap()
    }
}

