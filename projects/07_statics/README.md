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

## Lazy Static (Classic Approach)

### Steps to implement Lazy Static

1. Add dependency

    ```toml
    lazy_static = "1.4"
    ```

2. Use it

    ```rust
    use lazy_static::lazy_static;

    lazy_static! {
        static ref DATA: String = String::from("Hello");
    }
    ```

- Now:
  - Initialized at runtime (first use)
  - Still globally accessible

- What is static ref?
  - Not a real Rust keyword
  - Macro-generated safe wrapper

### Modern Rust Way (once_cell / Lazy)

- Preferred over `lazy_static`

```toml
once_cell = "1.18"
```

```rust
use once_cell::sync::Lazy;

static DATA: Lazy<String> = Lazy::new(|| {
    String::from("Hello Lazy")
});
```

> [!NOTE]
> Initialized only when used

### Why this is better

- No macros
- Cleaner syntax
- More flexible

## When to Use What

| Use Case        | Solution                  |
| --------------- | ------------------------- |
| Simple constant | `static`                  |
| Runtime init    | `Lazy`                    |
| Mutable global  | Avoid / use safe wrappers |

## Questions

- Difference between const and static
- Why can’t String be used in static directly?
- Why is static mut unsafe?
- What problem does Lazy solve?
