# Enums and Pattern Matching

## Enums

### What is an Enum?

- Enum = a type that can be one of several variants
- Example

```rust
enum Direction {
    Up,
    Down,
    Left,
    Right,
}
```

- Variables can be

```rust
let dir = Direction::Up;
```

### Why enums?

```rust
// Instead of:
let direction = "up"; // 🤡 string-based logic

```rust
// Use:
Direction::Up
```

> [!NOTE]
> Compiler now enforces correctness (no typos like "upp" ruining your life)

### Enum with Data

- Variants can carry data
- Example

```rust
enum Message {
    Quit,
    Move(i32, i32),
    Write(String),
}
```

- Usage

```rust
let m1 = Message::Quit;
let m2 = Message::Move(10, 20);
let m3 = Message::Write(String::from("hello"));
```

- Enum = combination of:
  - type safety
  - data modeling
  - state representation

## Pattern Matching

- IMPORTANT RULE
  - match must be exhaustive
- Rust:
  - Handle ALL cases or go home.

```rust
fn main() {
    let dir = Direction::Up;

    match dir {
        Direction::Up => println!("Going up"),
        Direction::Down => println!("Going down"),
        Direction::Left => println!("Going left"),
        Direction::Right => println!("Going right"),
    }
}
```

### Matching with Data

- Pattern Extracts Values.

```rust
fn process(msg: Message) {
    match msg {
        Message::Quit => println!("Quit"),
        Message::Move(x, y) => println!("Move to {}, {}", x, y),
        Message::Write(text) => println!("{}", text),
    }
}
```

### `_` Catch All

```rust
match dir {
    Direction::Up => println!("Up"),
    _ => println!("Something else"),
}
```

> [!TIP]
> Use carefully (can hide logic errors)

### `if let`

```rust
if let Direction::Up = dir {
    println!("Up");
}
```

> [!TIP]
> Cleaner when you care about ONE case

## When to use What?

| Use      | When           |
| -------- | -------------- |
| `match`  | multiple cases |
| `if let` | single case    |

## Questions

- Why enums are better than strings for state representation?
- What does “exhaustive match” mean and why is it important?
- Difference between `match` and `if let`
- How does pattern matching extract values?
