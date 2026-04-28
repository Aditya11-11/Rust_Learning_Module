# Functions and Understanding Ownership

## Slices

- How do we borrow parts of data efficiently?

### What is a Slice?

- Slice = reference to a portion of a collection

```rust
let s = String::from("hello world");

let hello = &s[0..5];
let world = &s[6..11];
```

- No copying
- Just references into original data

### Type

- &str = string slice

```rust
let s: &str = "hello";
```

#### Slice Syntax & Shortcuts

```rust
// Syntax
&s[start..end]

// Shortcuts
&s[..5]   // from start
&s[6..]   // till end
&s[..]    // whole string
```

> [!NOTE]
> Important
>
> Indices must be valid UTF-8 boundaries

```rust
let s = "नमस्ते";
let slice = &s[0..2]; // may panic as You don’t cut Unicode in half.
```

### Why &str is Powerful

- Works with:
  - String
  - string literals

```rust
fn print_str(s: &str) {
    println!("{}", s);
}


// This is called deref coercion
let s1 = String::from("hello");
let s2 = "world";

print_str(&s1);
print_str(s2);
```

## Array Slices

```rust
let arr = [1, 2, 3, 4, 5];

let slice = &arr[1..4]; // [2,3,4]

// &[i32]
```

## Why Slices Matter

- Without slices:
  - You’d copy data
  - Waste memory
  - Lose performance

- With slices:
  - Zero-cost abstraction
  - Safe
  - Efficient

## Questions

- What is a slice and why is it efficient?
- Difference between `String` and `&str` (real explanation)
- Why can slicing strings panic?
- Why do functions prefer `&str` over `&String`?
