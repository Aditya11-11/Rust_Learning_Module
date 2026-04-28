# Lazy static and static variable

## static variable

### What is a static Variable?

- A static is a globally allocated variable
- Exists for the entire lifetime of the program
- Example

```rust
static NAME: &str = "Rust";
```

- Key Properties:
  - Lives for `'static` lifetime
  - Stored in binary (not stack, not heap)
  - Must have fixed value at compile time
  - Must be constant

```rust
static X: i32 = 10; // allowed

static S: String = String::from("hello"); // NOT allowed
```

- Why?
  - Because:
    - String requires heap allocation -> runtime -> not allowed in static

### Mutable Static

```rust
static mut COUNTER: i32 = 0;

// Usage
unsafe {
    COUNTER += 1;
}
```

- Why unsafe?
  - Because:
    - No borrowing rules enforced
    - Can cause data races

> [!WARNING]
> Rust Says: If you use this, you better know what you're doing.

### Why static is Limited

- You cannot do:

```rust
static CONFIG: Vec<i32> = vec![1, 2, 3];
```

- Because:
- Needs heap
- Needs runtime initialization
