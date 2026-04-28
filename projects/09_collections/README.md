# Common Collections

## Vectors (`Vec<T>`)

### What is a Vector?

- `Vec<T>` = resizable array stored on heap

```rust
let v: Vec<i32> = Vec::new();

// or Easier way
let v = vec![1, 2, 3];
```

- Key Properties
  - Dynamic size
  - Heap allocated
  - Same type (T)

### Adding Elements

```rust
let mut v = Vec::new();

v.push(1);
v.push(2);
v.push(3);
```

> [!NOTE]
> Considering the fact that `v` must be `mut`

### Accessing Elements

#### Indexing

```rust
let v = vec![1, 2, 3];

let x = v[0]; // 1
```

- Dangerous

```rust
v[10]; // 💥 panic
```

#### Safe Access

```rust
match v.get(0) {
    Some(val) => println!("{}", val),
    None => println!("No value"),
}
```

- return `Option`

> [!NOTE]
> Rule
>
> Prefer .get() when safety matters

### Iterating

```rust
// Immutable
for val in &v {
    println!("{}", val);
}

// Mutable
for val in &mut v {
    *val += 1;
}
```

### Ownership + Vectors

```rust
let v = vec![String::from("a"), String::from("b")];

let first = &v[0];

// then
v.push(String::from("c")); // may cause error
```

- Why error you ask?
  - Vector might reallocate -> reference becomes invalid

> [!NOTE]
> Rule
>
> You cannot mutate a vector while holding references to its elements

### Storing Different Types

- Problem

```rust
// Not allowed
let v = vec![1, "hello"]; // error
```

- Solutions:

```rust
// Enum
enum Value {
    Int(i32),
    Text(String),
}
```

> [!TIP]
> Vector = contiguous memory block
>
> May relocate when resized

### Vectoer Questions

- Why is `Vec<T>` stored on heap?
- Difference between `v[i]` and `v.get(i)`
- Why can’t you mutate vector while holding reference?
- How do you store mixed types in a vector?

## Hashmaps (`HashMap<K, V>`)

### What is a HashMap?

- HashMap<K, V> = key-value store
- Example

```rust
use std::collections::HashMap;

let mut map = HashMap::new();
```

### Inserting values

- Key Points
  - Keys must be unique
  - Inserting same -> overrites

```rust
use std::collections::HashMap;

let mut scores = HashMap::new();

scores.insert(String::from("Alice"), 10);
scores.insert(String::from("Bob"), 20);
```

### Accessing values

```rust
let score = scores.get("Alice"); // returns Option<&V>
```

- Example

```rust
match scores.get("Alice") {
    Some(score) => println!("{}", score),
    None => println!("Not found"),
}
```

- Why Option?
  - Key might not exist -> safe handling required

### Iterating over Hashmap

```rust
for (key, value) in &scores {
    println!("{}: {}", key, value);
}
```

### Ownership + Hashmap

```rust
let key = String::from("Alice");
let value = 10;

scores.insert(key, value); // key & value invalid
```

- Why you ask?
  - Ownership moved into map

> [!NOTE]
> Rule
>
> HashMap owns its keys and values

### Updating Values

```rust
// Overwrite
scores.insert(String::from("Alice"), 50);

// Insert only if key doesn't exist
scores.entry(String::from("Alice")).or_insert(100);
```

- Returns mutable reference

```rust
let count = scores.entry(String::from("Alice")).or_insert(0);
*count += 1;
```

- entry() avoids:
  - checking existence manually
  - multiple lookups

### Counting Example

```rust
let text = "hello world hello";

let mut map = HashMap::new();

for word in text.split_whitespace() {
    let count = map.entry(word).or_insert(0);
    *count += 1;
}

// outputs
// hello -> 2  
// world -> 1
```

### Hashmap Questions

- Why does `get()` return `Option<&V>`?
- What happens when inserting the same key again?
- Why does HashMap take ownership of keys/values?
- What problem does `entry().or_insert()` solve?

## Hashsets (`HashSet<T>`)

### What is a HashSet?

- `HashSet<T>` = collection of unique values
- Example

```rust
use std::collections::HashSet;

let mut set = HashSet::new();
```

### Insertion in HashSet

```rust
set.insert(1);
set.insert(2);
set.insert(2);
```

- Results will look like:

    ```rust
    {1, 2}
    ```

> [!NOTE]
> Duplicates are always ignored in HashSet

### Checking for Existence

```rust
if set.contains(&1) {
    println!("Exists");
}
```

> [!NOTE]
> Uses reference

### Removing

```rust
set.remove(&1);
```

### Iterating over HashSet

```rust
for val in &set {
    println!("{}", val);
}
```

- Order is NOT guaranteed

- Why you ask?
  - Because:
    - Hash-based structure -> no ordering

### Set Operations

```rust
let a = HashSet::from([1, 2]);
let b = HashSet::from([2, 3]);

// Union
let union: Vec<_> = a.union(&b).cloned().collect(); // {1, 2, 3}

// Intersection
let inter: Vec<_> = a.intersection(&b).cloned().collect(); // {2}

// Difference
let diff: Vec<_> = a.difference(&b).cloned().collect(); // {1}

// Symmetric Difference
let sym: Vec<_> = a.symmetric_difference(&b).cloned().collect(); // {1, 3}
```

### Ownership Rules

```rust
let s = String::from("hello");
set.insert(s);
```

- `s` moved into set

### Requirements for T

- T must implement:
  - Eq
  - Hash

- Why you ask?
  - HashSet uses hashing to detect uniqueness

- Example

    ```rust
    #[derive(Hash, Eq, PartialEq)]
    struct User {
        id: i32,
    }
    ```

### HashSet vs Vec

| Feature    | Vec       | HashSet          |
| ---------- | --------- | ---------------- |
| Duplicates | allowed   | not allowed      |
| Order      | preserved | not guaranteed   |
| Lookup     | O(n)      | O(1) avg         |

### HashSet Questions

- What does `insert()` return in HashSet and why?
- Why does HashSet require `Hash` and `Eq`?
- Difference between HashSet and Vec (real use-case)
- Why is order not guaranteed?

## Strings (`String`)

### What is a String?

- String = heap-allocated, growable UTF-8 text

```rust
let s = String::from("hello");
```

- Internally
  - A String is:

    ```bash
    (pointer, length, capacity)
    ```

  - Same structure as `Vec<u8>`

> [!NOTE]
> String is essentially a wrapper over `Vec<u8>` with UTF-8 guarantees

### `String` vs `&str`

| Feature    | `String`  | `&str`      |
| ---------- | --------- | ----------- |
| Ownership  | owns data | borrows     |
| Mutability | mutable   | immutable   |
| Allocation | heap      | none (view) |

- You already know this — now we go deeper.

### Appending to a String

- push_str
  - Appends slice
  - Does NOT take ownership

    ```rust
    let mut s = String::from("Hello");
    s.push_str(" world");
    ```

- push
  - Adds a single character

    ```rust
    s.push('!');
    ```

### Concatenation (`+` operator)

```rust
let s1 = String::from("Hello ");
let s2 = String::from("world");

let s3 = s1 + &s2;
```

- VERY IMPORTANT
  - s1 is moved
  - s2 is borrowed

- Why you ask?
  - Because:

    ```rust
    fn add(self, s: &str) -> String
    ```

    - `+` is actually a method call

- Result

    ```rust
    // s1 invalid
    // s2 still valid
    ```

### `format!`

- No Ownership issues
- cleaner syntax / approach

```rust
let s1 = String::from("Hello");
let s2 = String::from("world");

let s3 = format!("{} {}", s1, s2);
```

> [!NOTE]
> Rule
>
> Prefer format! over + in most cases

### Why Indexing is NOT Allowed

```rust
let s = String::from("hello");

let c = s[0]; // error
```

- Because:
  - UTF-8 characters vary in size

    ```bash
    h = 1 byte  
    é = 2 bytes  
    🔥 = 4 bytes
    ```

  - Indexing would be unsafe

> [!NOTE]
> Rust Suggest
>
> You don’t randomly jump into UTF-8.

### Iterating Strings

#### `char`

```rust
for c in s.chars() {
    println!("{}", c);
}
```

#### `bytes`

```rust
for b in s.bytes() {
    println!("{}", b);
}
```

> [!TIP]
> Chosen based on need.

### Slicing Strings

```rust
let s = String::from("hello world");

let hello = &s[0..5];
```

> [!WARNING]
> Must be valid UTF-8 boundary

### String is NOT a “Character Array”

- It is:
  - A UTF-8 encoded byte buffer

- That’s why:
  - No indexing
  - Slicing rules exist
  - Iterators required

### String Questions

- Why is String implemented as `Vec<u8>`?
- Why does `+` move left operand but not right?
- Why is indexing disallowed?
- Difference between `.chars()` and `.bytes()`
