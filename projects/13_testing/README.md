# Testing

## Unit Testing

### What is Unit Testing?

- Testing small, isolated pieces of code (usually functions)

- Basic Test Structure

```rust
fn add(a: i32, b: i32) -> i32 {
    a + b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add() {
        assert_eq!(add(2, 3), 5);
    }
}
```

- Breakdown

| Part           | Meaning                     |
| -------------- | --------------------------- |
| `#[cfg(test)]` | compile only during testing |
| `mod tests`    | test module                 |
| `#[test]`      | marks test function         |
| `assert_eq!`   | checks expected == actual   |

- Running tests

```bash
cargo test
```

### Assertions

```rust
// Basic
assert!(true);

// Equality
assert_eq!(2 + 2, 4);
assert_ne!(2 + 2, 5);
```

### Testing for Panic

- Test passes if panic occurs

```rust
#[test]
#[should_panic]
fn test_panic() {
    panic!("This should panic");
}
```

### Custom Error Messages

```rust
assert_eq!(2 + 2, 5, "Math is broken");
```

### Private Functions Testing

```rust
fn internal() -> i32 {
    42
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_internal() {
        assert_eq!(internal(), 42);
    }
}
```

### Unit Testing Question

- What Happens in the following test? Pass or Fail? Why?

```rust
#[test]
fn test_fail() {
    assert_eq!(2 + 2, 5);
}
```

## Integration Testing

### What is Integration Testing?

- Testing how multiple parts work together
- Folder Structure

```bash
project/
 ├── src/
 │   └── lib.rs
 └── tests/
     └── integration_test.rs
```

- Example

```rust
// tests/integration_test.rs

use my_project::add;

#[test]
fn test_add() {
    assert_eq!(add(2, 3), 5);
}
```

> [!NOTE]
> Integration tests treat your crate as external library, So only pub items are accessible

### Integration Testing Question

- Can integration tests access private functions? Why or why not?

## Difference Between Unit and Integration Testing

| Type             | Scope           |
| ---------------- | --------------- |
| Unit test        | single function |
| Integration test | whole system    |

## Mocking

### What is Mocking?

- Replace real dependencies with fake ones

- Why?
  - Avoid database calls
  - Avoid network
  - Control behavior

### Rust Approach (Trait-Based)

```rust
trait Database {
    fn get_user(&self, id: u32) -> String;
}
```

- Real implementation

```rust
struct RealDb;

impl Database for RealDb {
    fn get_user(&self, id: u32) -> String {
        format!("User {}", id)
    }
}
```

- Mock implementation

```rust
struct MockDb;

impl Database for MockDb {
    fn get_user(&self, _id: u32) -> String {
        "Mock User".to_string()
    }
}
```

- Why Rust mocking feels different
  - No heavy mocking frameworks (usually)
  - Compile-time safety
  - Explicit design

> [!NOTE]
> Traits = dependency injection

## Property Based Testing

### What is Property Based Testing?

- Instead of testing specific cases, Test properties that should always hold

- Example
  - Instead of this:

    ```rust
    assert_eq!(add(2, 3), 5);
    ```

  - You test:
    - For all a, b → add(a, b) = b + a

### Using proptest

- Add in Cargo.toml

```toml
proptest = "1.0"
```

- In your test file

```rust
use proptest::prelude::*;

proptest! {
    #[test]
    fn test_add(a in 0..1000, b in 0..1000) {
        prop_assert_eq!(a + b, b + a);
    }
}
```

- What this does
  - Runs test with MANY random inputs

- Why powerful
  - Finds edge cases automatically
  - Catches hidden bugs
  - Stress tests logic

## Testing Questions

- Difference between unit and integration testing?
- Why are integration tests limited to `pub` items?
- Why does Rust prefer trait-based mocking?
- What problem does property-based testing solve?
