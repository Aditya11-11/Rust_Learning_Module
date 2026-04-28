# Debugging

- Before tools:
  - Rust already prevents most runtime bugs at compile time

- So debugging is usually about:
  - Logic errors
  - Unexpected state
  - Concurrency issues

- The Simplest Debugging Tool

```rust
println!("{:?}", value);
```

- requires

```rust
#[derive(Debug)]
struct User {
    name: String,
}
```

> [!NOTE]
> This alone solves ~70% of debugging

## dbg! Macro

```rust
let x = 5;
dbg!(x); // [src/main.rs:3] x = 5
```

### Why it’s better than `println!`

- Shows file + line
- Doesn’t require formatting
- Returns value (can be chained)

## `Rust-GDB`

### What is `Rust-GDB`?

- Wrapper around GDB configured for Rust
- Run Debugger

```bash
rust-gdb target/debug/your_binary
```

### Common Commands GDB

| Command      | Meaning          |
| ------------ | ---------------- |
| `break main` | set breakpoint   |
| `run`        | start program    |
| `next`       | next line        |
| `step`       | step into        |
| `print var`  | inspect variable |
| `continue`   | resume           |

### Example Flow

```bash
break main
run
next
print x
```

### Why use rust-gdb?

- Deep inspection
- Debug crashes
- Analyze memory

- Reality Check

> [!NOTE]
> GDB + Rust = not always friendly (because of optimizations + ownership model)

## `Rust-LLDB`

### What is `Rust-LLDB`?

- Wrapper around LLDB (better UX than GDB)

```bash
rust-lldb target/debug/your_binary
```

### Common Commands LLDB

| Command                      | Meaning           |
| ---------------------------- | ----------------- |
| `breakpoint set --name main` | set breakpoint    |
| `run`                        | run program       |
| `next`                       | next line         |
| `step`                       | step into         |
| `frame variable`             | inspect variables |

### Why LLDB is preferred

- Cleaner output
- Better Rust support
- Less painful experience

## Debug vs Release

```bash
cargo build       # debug build
cargo build --release
```

- Debugging works best in

```bash
cargo build
```

- Release build:
  - Optimized
  - Variables may disappear
  - Debugging becomes nightmare fuel

## Debugging Concurrency (Reality)

- Rust prevents:
  - data races
  - invalid memory

- But NOT:
  - logic races
  - deadlocks

- Tools:
  - logs (println!, dbg!)
  - thread tracing
  - careful design

## Debugging Question Pratical

- If this deadlocks:

```rust
let a = lock1.lock();
let b = lock2.lock();
```

- and another thread does:

```rust
let b = lock2.lock();
let a = lock1.lock();
```

- What’s happening in the code snippets above?

## Debugging Questions

- Why is `dbg!` often better than `println!`?
- When should you use `rust-gdb` vs logs?
- Why is debugging harder in release mode?
- What kind of bugs Rust cannot prevent?
