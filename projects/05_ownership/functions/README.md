# Functions and Understanding Ownership

## Functions

- Basic Function

```rust
fn add(a: i32, b: i32) -> i32 {
    a + b
}
```

- Breakdown:
  - `fn` -> keyword
  - `add` -> function name
  - `(a: i32, b: i32)` -> parameters (type REQUIRED)
  - `-> i32`-> return type
  - `a + b` -> last expression = return

> [!NOTE]
> Rule 1: Rust is Expression-Based
>
> Last line without `;` = return value

### Explicit Return

- Works, but usually avoided unless needed.

```rust
fn add(a: i32, b: i32) -> i32 {
    return a + b;
}
```

### Whn to use `return`

- Early exit
- Complex logic

```rust
fn check(x: i32) -> i32 {
    if x < 0 {
        return 0;
    }
    x
}
```

### Functions with no return

- Return type = ()

```rust
fn greet() {
    println!("Hello!");
}
```

### Unit Type

- Think:- Function exists for side effects, not value

```rust
fn do_nothing() -> () {
    ()
}
```

### Function parameters

- Must define types

```rust
fn print_value(x: i32) {
    println!("{}", x);
}
```

### Multiple Parameters

```rust
fn sum(a: i32, b: i32, c: i32) -> i32 {
    a + b + c
}
```

### Function Calling

```rust
fn main() {
    let result = add(5, 3);
    println!("{}", result);
}
```

### Functions as Expressions

- Functions return values → can be used anywhere expressions are used

```rust
fn square(x: i32) -> i32 {
    x * x
}

fn main() {
    let y = square(4);
}
```

### Shadowing inside functions

```rust
fn main() {
    let x = 5;
    let x = x + 1;

    println!("{}", x);
}
```

### Statements vs Expressions

- Statement (no return)

```rust
let x = 5;
```

- Expression (return value)

```rust
let y = {
    let x = 3;
    x + 1
};
```

### Function Scope

- Variables declared inside a function are only accessible inside that function, in other words variables are scoped.

```rust
fn main() {
    let x = 10;
}

fn test() {
    println!("{}", x); // not accessible
}
```

### Nested blocks

```rust
fn main() {
    let x = 5;

    {
        let y = 10;
        println!("{}", x); // accessible
    }

    println!("{}", y); // not accessible
}
```

## Questions

- Why does removing `;` change return behavior?
- Difference between `statement` and `expression`?
- When should you use `return` explicitly?
- What is `()` and when is it used?
