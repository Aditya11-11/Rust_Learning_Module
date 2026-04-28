# Common Programming Concepts

## Control Flow

### if Expressions

```rust
fn main() {
    let number = 10;

    if number > 5 {
        println!("Greater than 5");
    } else {
        println!("Less or equal to 5");
    }
}
```

- Important Rule :- Condition MUST be bool

```rust
if number {
    // ❌ Rust: “What even is this?”
}
```

> [!NOTE]
> No truthy/falsy nonsense like JavaScript.

#### `if` is an Expression

- Rust doesn’t just run if… statements, It returns a value.

```rust
fn main() {
    let number = 10;

    let result = if number > 5 {
        "big"
    } else {
        "small"
    };

    println!("{}", result);
}
```

#### Rule

- Both branches of an `if` expression must return the same type.

```rust
let x = if true {
    5
} else {
    "hello" // ❌ compile error
};
```

### loop (Infinite Loop)

```rust
fn main() {
    let mut count = 0;

    loop {
        count += 1;

        if count == 3 {
            break;
        }
    }

    println!("Done");
}
```

- Loop can return a value

```rust
fn main() {
    let mut count = 0;

    let result = loop {
        count += 1;

        if count == 5 {
            break count * 2;
        }
    };

    println!("{}", result); // 10
}
```

### while

```rust
fn main() {
    let mut number = 3;

    while number != 0 {
        println!("{}", number);
        number -= 1;
    }

    println!("LIFTOFF!!!");
}
```

- Use When:- you don't know the exact iteration count

### for Loop (Most Used)

- Loop through an Array

```rust
fn main() {
    let arr = [10, 20, 30];

    for val in arr {
        println!("{}", val);
    }
}
```

- Range

```rust
for i in 1..5 {
    println!("{}", i);
}
```

- Inclusive Range

```rust
for i in 1..=5 {
    println!("{}", i);
}
```

## Questions

- Why is `if` called an expression in Rust?
- Why must both branches return same type?
- Difference between `loop`, `while`, and `for` (real-world usage)
- What does `.rev()` do?
