# Lifetimes

- Lifetimes in Rust are a way to ensure memory safety by enforcing that references are valid as long as they are needed. They describe the scope for which a reference is valid, preventing dangling references (references to data that has been deallocated). Lifetimes are an important feature in Rust’s ownership system, especially when working with multiple references.

- Lifetimes are not about the duration of the object in memory, but about ensuring that references are used correctly so that they don't outlive the data they point to.

## Rules of Lifetimes

- **Every reference has a lifetime**: The compiler tracks the scope in which references are valid and ensures they don't outlive the data they point to.
- **Lifetimes are inferred**: In many cases, Rust is able to infer lifetimes automatically, especially for simple cases. But sometimes lifetimes must be explicitly specified.
- **Lifetime annotations don’t change how long a reference lives**: They only tell the compiler how the lifetimes of different references relate to each other.
- **Lifetime elision rules**: Rust has rules for eliding (omitting) lifetimes when the relationships are clear, reducing the need for explicit annotations in many cases.
- **Multiple references with different lifetimes**: You can have multiple references with different lifetimes, but the compiler ensures they don’t overlap in ways that would cause errors.

## What Problem Do Lifetimes Solve?

- Prevent dangling references

```rust
// Problem
fn main() {
    let r;

    {
        let x = 5;
        r = &x; // ❌ x will be dropped
    }

    println!("{}", r); // 💥 invalid reference
}
```

- Rust forbids this at compile time
- Lifetimes ensure references are always valid

## Lifetime Annotations Syntax

```rust
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() {
        x
    } else {
        y
    }
}
```

- What is `'a`?
  - `'a` = lifetime parameter

- It means:
  - The returned reference lives as long as both inputs

> [!NOTE]
> Lifetimes do NOT change runtime behavior. They are compile-time checks only

## Why This is Needed

```rust
fn longest(x: &str, y: &str) -> &str {
    // ❌ compiler doesn't know which one is returned
}
```

- Rust needs:
  - clear relationship between inputs and output

> [!NOTE]
> Lifetimes describe relationships, not durations

## Lifetime Rules (Elision)

- Rust can infer lifetimes in simple cases:
  - Rule 1: Each reference gets its own lifetime
  - Rule 2: If one input → output gets same lifetime

    ```rust
    fn first(s: &str) -> &str {
        s
    }
    ```

  - Rule 3: If &self exists → output tied to self

> [!NOTE]
> That’s why you usually don’t write lifetimes manually

## Structs with References

- Struct must declare lifetime

```rust
struct Book<'a> {
    title: &'a str,
}
```

> [!NOTE]
> Book cannot outlive the string it references

## Dangling Prevention

- `s` is dropped -> reference is invalid

```rust
fn bad() -> &str {
    let s = String::from("hello");
    &s // ❌ invalid
}
```

## Static Lifetime

- Lives for entire program

```rust
let s: &'static str = "hello";
```

> [!NOTE]
> String literals are 'static

## Lifetime Questions

- What problem do lifetimes solve?
- What does `'a` actually represent?
- Why are lifetimes about relationships, not time?
- Why do structs with references need lifetimes?
