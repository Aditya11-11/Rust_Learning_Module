/* Serializing with serde_json

	serde_json is a powerful and easy-to-use JSON serialization and deserialization library for Rust.

	To use serde_json, add it as a dependency in your Cargo.toml file:

	[dependencies]
	serde_json = "1.0"

	Then, import the serde_json crate in your code:

	use serde_json;

	Let's start by creating a struct called `Person` that has four fields: `name`, `age`, `height`, and `weight`.

	We will create an instance of the `Person` struct and serialize it to a JSON string using serde_json.
*/


/* Deserializing with serde_json

	serde_json is a powerful and easy-to-use JSON serialization and deserialization library for Rust.

	To use serde_json, add it as a dependency in your Cargo.toml file:

	[dependencies]
	serde_json = "1.0"

	Then, import the serde_json crate in your code:

	use serde_json;

	Let's start by creating a struct called `Person` that has four fields: `name`, `age`, `height`, and `weight`.

	We will create a JSON string containing the serialized `Person` struct and deserialize it to a `Person` struct using serde_json.
*/

// Importing serde_json and serde for serialization
// use serde_json;
// use serde::{Serialize, Deserialize};

// // Defining a struct with Serialize trait
// #[derive(Serialize, Deserialize, Debug)]
// // #[allow(dead_code)]
// struct Person {
// 	name: String,
// 	age: u8,
// 	height: f32,
// 	weight: f32,
// }

use _4_1_serialize_json_::{Person};

// use std::string;
// use lib::Person;

// #[allow(dead_code)]
fn main() {
	// Creating an instance of the Person struct
	let person: Person = Person {
		name: String::from("Ellis"),
		age: 25,
		height: 1.75,
		weight: 70.0,
	};

let json_string = person.json_to_string();
println!("Serialized JSON: {:#?}", json_string);

let person = Person::string_to_person(&json_string);	
// println!("Deserialized Person: {:?}", person);

	// Serializing the Person struct to a JSON string
	// let json_string = serde_json::to_string(&person).unwrap();

	// // Printing the JSON string
	// println!("Serialized JSON: {}", json_string);



	// // Creating a JSON string containing the serialized Person struct
	// let json_string = r#"{"name": "Jhon", "age": 25, "height": 1.75, "weight": 70.0}"#;

	// // Deserializing the JSON string to a Person struct
	// let person: Person = serde_json::from_str(json_string).unwrap();

	// Printing the deserialized Person struct
	println!("Deserialized Person: {:?}", person);
	println!("Name: {}", person.name);
	println!("Age: {}", person.age);
	println!("Height: {}", person.height);
	println!("Weight: {}", person.weight);
}