# Serde JSON

## Table of Contents

- [Serde JSON](#serde-json)
  - [Table of Contents](#table-of-contents)
  - [Introduction](#introduction)
  - [What is Serde?](#what-is-serde)
  - [Installing Serde JSON](#installing-serde-json)
  - [Serializing JSON](#serializing-json)
  - [Deserializing JSON](#deserializing-json)
  - [What is `unwrap()`?](#what-is-unwrap)
  - [Conclusion](#conclusion)
  - [Resources](#resources)
  - [Additional Resources](#additional-resources)
  - [Questions](#questions)

## Introduction

Serde JSON is a powerful and easy-to-use JSON serialization and deserialization library for Rust. It provides a simple and efficient way to convert Rust data structures into JSON and vice versa.

By using Serde JSON, you can easily serialize and deserialize JSON data in your Rust programs. This can be useful for a variety of purposes, such as sending data over the network, storing data in a database, or sharing data between different parts of your application.

In this tutorial, we will cover the basics of using Serde JSON to serialize and deserialize JSON data in Rust. We will start by installing Serde JSON and then learn how to serialize and deserialize JSON data using Serde JSON.

## What is Serde?

- Serde = Serialization + Deserialization
  - Serialize → Rust → JSON
  - Deserialize → JSON → Rust

- Think of serde like:
  - Convert between Rust structs and external data

- Why This Matters
  - Because in real world:
    - APIs return JSON
    - Databases store JSON
    - Config files = JSON
- Without Serde:
  - You suffer manually parsing strings like a caveman

## Installing Serde JSON

To use Serde JSON, add it as a dependency in your Cargo.toml file:

```toml
[dependencies]
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
```

Then, import the `serde_json` crate in your code:

```rust
use serde_json;
```

## Serializing JSON

To serialize a Rust data structure to JSON, use the `serde_json::to_string()` function. This function takes a reference to the data structure as an argument and returns a `Result` containing the serialized JSON string on success or an error on failure.

Here's an example of how to serialize a `Person` struct to JSON:

```rust
use serde_json;

struct Person {
    name: String,
    age: u8,
    height: f32,
    weight: f32,
}

fn main() {
    let person = Person {
        name: String::from("Ellis"),
        age: 25,
        height: 1.75,
        weight: 70.0,
    };

    let json_string = serde_json::to_string(&person).unwrap();

    println!("{}", json_string);
}
```

In this example, we create an instance of the `Person` struct and serialize it to a JSON string using `serde_json::to_string()`. The `unwrap()` method is used to handle any errors that may occur during serialization.

## Deserializing JSON

To deserialize JSON to a Rust data structure, use the `serde_json::from_str()` function. This function takes a string slice containing the JSON data as an argument and returns a `Result` containing the deserialized data structure on success or an error on failure.

Here's an example of how to deserialize a JSON string to a `Person` struct:

```rust
use serde_json;

struct Person {
    name: String,
    age: u8,
    height: f32,
    weight: f32,
}

fn main() {
    let json_string = r#"{"name": "Ellis", "age": 25, "height": 1.75, "weight": 70.0}"#;

    let person: Person = serde_json::from_str(json_string).unwrap();

    println!("Name: {}", person.name);
    println!("Age: {}", person.age);
    println!("Height: {}", person.height);
    println!("Weight: {}", person.weight);
}
```

In this example, we create a JSON string containing the serialized `Person` struct and deserialize it to a `Person` struct using `serde_json::from_str()`. The `unwrap()` method is used to handle any errors that may occur during deserialization.

## What is `unwrap()`?

- It means:
  - I'm confident this won't fail… crash if it does.

> [!NOTE]
> We'll fix this later with proper error handling.

## Conclusion

Serde JSON is a powerful and easy-to-use JSON serialization and deserialization library for Rust. It provides a simple and efficient way to convert Rust data structures into JSON and vice versa. By using Serde JSON, you can easily serialize and deserialize JSON data in your Rust programs.

## Resources

- [Serde JSON Documentation](https://docs.rs/serde_json/latest/serde_json/)
- [Serde JSON GitHub Repository](https://github.com/serde-rs/json)

## Additional Resources

- [Rust Documentation](https://doc.rust-lang.org/)
- [Rust Programming Language](https://www.rust-lang.org/)

## Questions

- What is `serialization` vs `deserialization`?
- Why do we need `#[derive(Serialize, Deserialize)]`?
- What does `unwrap()` actually do?
- Why use `Option` in structs for JSON?
