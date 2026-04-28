# Closures

- In Rust, a closure is a function that can be stored in a variable and called later. Closures are similar to functions, but they can capture variables from their surrounding environment.

- Closures are useful when you want to create a function that can be called later, without having to define a separate function. They are particularly useful for writing functional-style code, where you want to pass a function as an argument to another function, or return a function as a result.

- Closures are defined using the `|` symbol, followed by the parameter list and the return type. The parameter list is enclosed in parentheses, and the return type is specified after the `->` symbol.

## What is a Closure?

- Closure = anonymous function that can capture environment

```rust
// Function Example
fn add(a: i32, b: i32) -> i32 {
    a + b
}

// Closure Example
let add = |a: i32, b: i32| -> i32 {
    a + b
};
```

> [!NOTE]
> Key Difference: Closures can capture variables from surrounding scope.

## Simple Closure

- Types inferred automatically

```rust
let add = |a, b| a + b;

println!("{}", add(2, 3));
```

## Capturing Environment

- Closure uses `x` without passing it

```rust
let x = 10;

let print = || {
    println!("{}", x);
};
```

> [!NOTE]
> Functions cannot do this directly but Closures can.

## How Closures Capture

- Closures capture in three ways:

  1. Immutable Borrow (&T)

        ```rust
        let x = 10;
        let c = || println!("{}", x);
        ```

  2. Immutable Borrow (&T)

        ```rust
        let mut x = 10;
        let mut c = || { x += 1; };
        ```

  3. Ownership (T)

        ```rust
        let s = String::from("hello");
        let c = move || { println!("{}", s); };
        ```

  - move forces ownership transfer

> [!NOTE]
> Closure decides how to capture based on usage

## Closure Traits

- Closures implement one of:

| Trait    | Meaning          |
| -------- | ---------------- |
| `Fn`     | immutable borrow |
| `FnMut`  | mutable borrow   |
| `FnOnce` | takes ownership  |

- You don’t write these manually usually

## Closures in Functions

```rust
fn apply<F>(f: F)
where
    F: Fn(i32) -> i32,
{
    println!("{}", f(5));
}

// Usage
apply(|x| x + 1);
```

> [!TIP]
> Generics + Traits + Closures = power combo

## move Closures

- `s` moved into closure.
- Cannot use `s` after.

```rust
let s = String::from("hello");

let c = move || {
    println!("{}", s);
};
```

## Closure Questions

- What makes closures different from functions?
- How do closures capture variables?
- Difference between `Fn`, `FnMut`, `FnOnce`
- What does `move` do in closures?
