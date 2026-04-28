# Common Programming Concepts

## Variables

```rust
fn main() {
    let x = 5;
    println!("{}", x);
}
```

> [!TIP]
> Important Rule
> Variables are immutable by default
>
> Rust assumes: You probably shouldn’t change things unless you really mean it.

## Mutable Variables

```rust
let mut x = 5;
x = 10;
```

- Why This Matters
  - Rust forces you to think:
    - Is this value supposed to change?
    - Or should it stay constant?

> [!NOTE]
> This prevents bugs before they exist.

## Shadowing

```rust
let x = 5;
let x = x + 1;
let x = x * 2;

println!("{}", x); // 12
```

- You're not mutating.
- You're creating a new variable with same name.

## Shadowing vs mut

| Feature      | `mut`              | Shadowing       |
| ------------ | ------------------ | --------------- |
| Change value | Allowed            | Allowed         |
| Change type  | Not - Allowed      | Allowed         |
| Re-declare   | Not - Allowed      | Allowed         |

- Try doing that with `mut`. Rust will laugh at you.

```rust
let spaces = "   ";
let spaces = spaces.len();
```

## Constants

- Rules:
  - Must use const (not let)
  - MUST have type
  - Cannot be mutable
  - Naming convention → UPPERCASE

## Let vs Const

| Feature       | `let`          | `const`                      |
| ------------- | -------------- | ---------------------------- |
| Mutable       | optional       | Not - Allowed                |
| Type required | Not - Allowed  | Allowed                      |
| Runtime       | Allowed        | Not - Allowed (compile-time) |

## Questions

- Why does Rust make variables immutable by default?
- Difference between shadowing and `mut` (real explanation, not table copy)
- When would you use `const` instead of `let`?
