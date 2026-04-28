# Defining Structs

## What is a Struct?

- A struct is:
  - A custom data type that groups related data

- Real-world analogy

```rust
// Instead of
let name = "John";
let age = 25;
let email = "john@email.com";


// You Group Them Together
struct User {
    name: String,
    age: u32,
    email: String,
}
```

### Basic Struct

```rust
struct User {
    name: String,
    age: u32,
    active: bool,
}
```

### Creating Instances of Structs

```rust
fn main() {
    let user1 = User {
        name: String::from("Alice"),
        age: 30,
        active: true,
    };

    println!("{}", user1.name);
}
```

### Mutability of Struct

- Entire struct must be mutable, not individual fields

```rust
let mut user1 = User {
    name: String::from("Alice"),
    age: 30,
    active: true,
};

user1.age = 31; // allowed
```

### Struct Update Syntax

```rust
let user2 = User {
    name: String::from("Bob"),
    ..user1
};
```

> [!WARNING]
> This moves values (ownership 👀)
>
> If `name` is moved:
>
> `user1.name` becomes invalid

### Tuple Structs

- No named fields, but structured grouping

```rust
struct Color(i32, i32, i32);

fn main() {
    let black = Color(0, 0, 0);
    println!("{}", black.0);
}
```

### Unit-like Struct

- Used for:
  - marker types
  - traits
  - special patterns

```rust
struct AlwaysEqual;
```

- Why Structs Matter

- Because Rust is:
  - Type-driven

- Instead of passing random variables:
  - You create meaningful types

## Questions

- Why use struct instead of multiple variables?
- Why must entire struct be `mut` instead of individual fields?
- What happens internally in struct update (`..user1`)?
- Difference between normal struct, tuple struct, and unit struct (real use cases)
