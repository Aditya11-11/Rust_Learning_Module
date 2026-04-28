# Functions and Understanding Ownership

## Ownership

- Who owns the data, and what happens when ownership changes?

### Core Rule

- Each value in Rust has exactly ONE owner.
- Example

```rust
fn main() {
    let s = String::from("hello");
}
```

- `s` owns the string `"hello"`.

### Scope = Lifetime

- When owner goes out of scope:
- Memory is freed automatically

```rust
{
    let s = String::from("hello");
} // dropped here
```

> [!NOTE]
> No GC. No manual free. Just rules.

### Move Semantics

- What happened?
  - Ownership moved:
    - s1 → invalid
    - s2 → owns the data

```rust
fn main() {
    let s1 = String::from("hello");
    let s2 = s1;
}
```

- Why NOT copy
  - Because `String`:
    - Stored on heap
    - Has pointer + metadata
  - If copied:
    - Two owners → double free

### Copy Types

- Why?
  - i32 is a Copy type

- Copy Types are:
  - Stack only
  - Fixed size
  - No heap allocation
Examples:
  - integers
  - bool
  - char
  - tuples (if all elements are Copy)

> [!NOTE]
> These are duplicated, not moved

### Clone

- Now:
  - Both valid
  - Two separate heap allocations

```rust
let s1 = String::from("hello");
let s2 = s1.clone();
```

- Use it when:
  - You need duplication
  - Not as a lazy fix

> [!WARNING]
> .clone() = more memory + more CPU

### Ownership and Functions

- Passing = moving ownership

```rust
fn main() {
    let s = String::from("hello");
    takes(s);

    // s is gone here ❌
}

fn takes(x: String) {
    println!("{}", x);
}
```

### Returning Ownership

- Ownership moves like a baton in relay race

```rust
fn main() {
    let s1 = give();
    let s2 = take_and_return(s1);
}

fn give() -> String {
    String::from("hello")
}

fn take_and_return(s: String) -> String {
    s
}
```

### Ownership Summary

| Action           | Result             |
| ---------------- | ------------------ |
| Assign non-Copy  | move               |
| Assign Copy      | copy               |
| Pass to function | move               |
| Return value     | transfer ownership |
| `.clone()`       | deep copy          |

### Ownership Questions

- Why does Rust move `String` instead of copying it?
- What problem does ownership solve (real-world)?
- Difference between move and clone (not syntax—concept)
- Why are some types Copy and others not?

## Borrowing

- How do I use data without taking ownership?

### What is Borrowing?

- Borrowing = temporary access without ownership transfer

```rust
fn main() {
    let s = String::from("hello");

    print_len(&s);

    println!("{}", s); // ✅ still valid
}

fn print_len(s: &String) {
    println!("{}", s.len());
}
```

- `&s` = reference
- `s` still ows the data

> [!NOTE]
> Borrowing uses the data, it doesn't owning it.

### Immutable References

- Multiple Readers = safe.

```rust
let r1 = &s;
let r2 = &s;
```

> [!NOTE]
> Rule
>
> You can have MANY immutable references

### Mutable Reference

- One writer allowed.

```rust
let mut s = String::from("hello");

let r = &mut s;
r.push_str(" world");
```

> [!NOTE]
> Rule
>
> Only ONE mutable reference at a time

- WHY?

- To prevent:
  - Data races
  - Undefined behavior

### No Mixing Rule

- Cannot mix:
  - immutable + mutable

```rust
let r1 = &s;
let r2 = &mut s; // error
```

> [!NOTE]
> Rule
>
> Either:- `many readers` OR `one writer` NEVER both

### Scope Matters

- Rust tracks last usage, not just declaration

```rust
let mut s = String::from("hello");

let r1 = &s;
println!("{}", r1); // last use of r1

let r2 = &mut s; // ✅ allowed
```

### Dangling References

- s is dropped
- reference becomes invalid
- Rust blocks this at compile time

```rust
fn dangle() -> &String {
    let s = String::from("hello");
    &s // invalid
}

// Correct Version
fn no_dangle() -> String {
    let s = String::from("hello");
    s
} // Return ownership instead
```

> [!NOTE]
> Rule
>
> References must always be valid

### Borrowing Summary

| Rule          | Meaning          |
| ------------- | ---------------- |
| `&T`          | immutable borrow |
| `&mut T`      | mutable borrow   |
| Many `&T`     | allowed          |
| One `&mut T`  | allowed          |
| Mix           | not allowed      |
| Dangling refs | compile error    |

### Borrowing Questions

- Why does Rust allow multiple immutable references but only one mutable?
- What problem does borrowing solve compared to ownership alone?
- Why is mixing mutable and immutable references dangerous?
- What is a dangling reference and how does Rust prevent it?
