# Error Handling

- Error handling in Rust is a key feature that ensures safety and robustness in programs. Rust uses two primary types for error handling:

  - Unrecoverable -> `panic!`

    ```rust
    panic!("Something went wrong");
    ```

    - Program Crashes Immediately

  - Recoverable -> `Result<T, E>`

    ```rust
    Result<T, E>
    ```

    - Either:
      - Ok(value)
      - Err(error)

> [!NOTE]
> Rust forces you to handle errors explicitly
>
> No silent failures. No hidden exceptions.

## `panic!` in Practice

```rust
let v = vec![1, 2, 3];
v[10]; // 💥 panic
```

- Out-Of-Bound -> Crash

- When to use panic?
  - Bug in code
  - Impossible state
  - Prototyping

- When NOT to use panic:
  - user input errors
  - network failures

## `Result<T, E>` in Practice

```rust
use std::fs::File;

let file = File::open("hello.txt");
```

- Returns

```rust
Result<File, std::io::Error>
```

### Handling Result with match

```rust
match file {
    Ok(f) => println!("File opened"),
    Err(e) => println!("Error: {}", e),
}
```

## `unwrap()` and `expect()`

- `unwrap()`
  - if error -> panic

    ```rust
    let f = File::open("a.txt").unwrap();
    ```

- `expect()`
  - Same as `unwrap()` but with a custom message

    ```rust
    let f = File::open("a.txt").expect("File not found");
    ```

> [!NOTE]
> Rust suggest
>
> Use `expect()` instead of `unwrap()` for better debugging.

## Propagating Errors (`?` operator)

- If error:
  - returned automatically
- If success:
  - value extracted

```rust
use std::fs::File;
use std::io::Error;

fn open_file() -> Result<File, Error> {
    let f = File::open("hello.txt")?;
    Ok(f)
}
```

### Equivalent to

```rust
match File::open("hello.txt") {
    Ok(f) => f,
    Err(e) => return Err(e),
}
```

### Chaining with `?`

- Chaining with `?` is a convenient way to propagate errors.
  - Clean and readable
  - No nested match

```rust
use std::fs::File;
use std::io::{self, Read};

fn read_file() -> Result<String, io::Error> {
    let mut file = File::open("a.txt")?;
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;
    Ok(contents)
}
```

## Best Practices

- Use Result for:
  - expected failures
  - I/O
  - parsing

- Avoid panic! for:
  - normal errors

- Use unwrap() only:
  - quick prototypes
  - tests

## Error Handling Questions

- Difference between `panic!` and `Result`
- When should you use `unwrap()` vs proper handling?
- What does `?` actually do?
- Why can’t `?` be used in every function?
