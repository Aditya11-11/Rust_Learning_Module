# Common Programming Concepts

## Comments in Rust

### Single Line Comments

```rust
// This is a comment
```

### Multi Line Comments

```rust
/* 
   This is a
   multi-line comment
*/
```

### Nested Comments

```rust
/* 
   Outer comment
   /* inner comment */
*/
```

### Why Comments Matter

- Rust doesn’t encourage useless comments like:

```rust
let x = 5; // assign 5 to x 🤡
```

> [!NOTE]
> Instead, it encourages: Documentation comments

## Documentation Comments

```rust
/// Adds two numbers together
fn add(a: i32, b: i32) -> i32 {
    a + b
}
```

- This is NOT just a comment
- This becomes: Official documentation

## cargo doc

```bash
cargo doc --open
```

- What happens:
  - Generates HTML docs
  - Opens in browser
- Includes:
  - Your functions
  - Your comments
  - Your modules

- Think of it like:
  - Auto-generated documentation website for your code
- Without writing Markdown manually.

- Example

```rust
/// Calculates square of a number
fn square(x: i32) -> i32 {
    x * x
}

fn main() {
    println!("{}", square(5));
}
```

- Then Run:

```bash
cargo doc --open
```

- You’ll see your function documented like a mini API.

## Advanced: Module Docs

```rust
//! This module handles math operations

fn add(a: i32, b: i32) -> i32 {
    a + b
}
```

## Differences

| Syntax | Scope              |
| ------ | ------------------ |
| `///`  | next item          |
| `//!`  | entire module/file |

## Questions

- Difference between `//`, `///`, and `//!`
- Why is `cargo doc` actually useful in real projects?
- When would you use documentation comments instead of normal comments?
