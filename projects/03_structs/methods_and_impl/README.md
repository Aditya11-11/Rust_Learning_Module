# Defining Structs

## `IMPL` Blocks

- What is impl?
  - impl = implementation block
  - It lets you define methods on a struct

```rust
struct User {
    name: String,
    age: u32,
}

impl User {
    fn greet(&self) {
        println!("Hello, my name is {}", self.name);
    }
}
```

- Using it:

```rust
fn main() {
    let user = User {
        name: String::from("Alice"),
        age: 30,
    };

    user.greet();
}
```

### What is self?

- self = instance of the struct

#### Types of self

- `&self` (most common)
  - Borrow (read-only)
  - No ownership transfer

```rust
fn greet(&self)
```

- `&mut` self
  - Mutable borrow
  - Can modify struct

```rust
fn birthday(&mut self) {
    self.age += 1;
}
```

- self
  - Takes ownership
  - Original variable is gone after call

```rust
fn consume(self)
```

### Associated Functions (Static Methods)

```rust
impl User {
    fn new(name: String, age: u32) -> User {
        User { name, age }
    }
}
```

- Usage
  - No self → not tied to instance
  - Used as constructor pattern

```rust
let user = User::new(String::from("Bob"), 25);
```

- Why impl Matters
  - Because Rust is:
    - Not OOP in traditional sense
    - But supports data + behavior association

- Important Insight
  - Rust separates:
    - Data (struct)
    - Behavior (impl)

  - This gives flexibility:
    - Multiple impl blocks
    - Trait implementations later

## Questions

- Difference between `&self`, `&mut self`, and `self`
- Why do we use associated functions (`User::new`)?
- What happens when a method takes `self`?
- Why does Rust separate struct and impl instead of putting methods inside struct like OOP?
