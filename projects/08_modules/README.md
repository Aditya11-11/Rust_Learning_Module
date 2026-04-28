# Managing Growing Projects with Packages, Crates, and Modules

## Packages & Crates

### Packages

#### What is a Package?

- A package is:
  - A Cargo project (what `cargo new` creates)

- Contains:
  - Cargo.toml
  - One or more crates

```bash
my_project/
 ├── Cargo.toml   <- package definition
 └── src/
     └── main.rs  <- crate
```

- Rule:
  - A package = container
  - Crates = actual compiled units

### Crates

#### What is a Crate?

- A crate is:
  - The smallest unit Rust compiles

##### Two types of crates
  
###### Binary crates

- Binary Crate
  - Has main()
  - Executable

```rust
fn main() {
    println!("Hello");
}
```

###### Library crates

- Library Crate
  - No main()
  - Provides functionality

```rust
pub fn greet() {
    println!("Hello");
}
```

### File Mapping

| File      | Crate Type |
| --------- | ---------- |
| `main.rs` | Binary     |
| `lib.rs`  | Library    |

> [!NOTE]
> One package can have:
>> Multiple binary crates
>>
>> One library crate

### Why This Structure Exists

- Rust separates:
  - Executables
  - Reusable logic

- This enables:
  - Clean architecture
  - Code reuse
  - Testability

- Example Structure

```bash
my_project/
 ├── Cargo.toml
 └── src/
     ├── main.rs
     └── lib.rs
```

> [!NOTE]
> main.rs uses lib.rs

```rust
// main.rs
use my_project::greet;

fn main() {
    greet();
}

// lib.rs
pub fn greet() {
    println!("Hello from lib");
}
```

- Key Idea
  - lib.rs = reusable core
  - main.rs = entry point

### Packages & Crates Questions

- Difference between package and crate (clear distinction)
- Binary vs library crate (real use case difference)
- Why Rust separates main.rs and lib.rs
- How many crates can a package have?

## Modules

### What is a Module?

- Module = a way to organize code inside a crate
- Purpose
  - Group related code
  - Control visibility
  - Avoid naming conflicts

- Example

```rust
mod math {
    fn add(a: i32, b: i32) -> i32 {
        a + b
    }
}
```

- `math` is a module
- `add` is inside it

### Everything is Private by Default

```rust
mod math {
    fn add(a: i32, b: i32) -> i32 {
        a + b
    }
}

fn main() {
    math::add(2, 3); // ❌ error (private)
}
```

> [!NOTE]
> Rule
>
> Items are private unless marked pub

### Making things public

```rust
mod math {
    pub fn add(a: i32, b: i32) -> i32 {
        a + b
    }
}

fn main() {
    math::add(2, 3); // ✅ works
}
```

### Nested Modules

```rust
mod math {
    pub mod advanced {
        pub fn square(x: i32) -> i32 {
            x * x
        }
    }
}
```

- can be accessed with `math::advanced::square(4);`

### Modules form a tree structure

```bash
crate
 └── math
      └── advanced
           └── square
```

### File-Based Modules

- Instead of inline modules:

```bash
src/
 ├── main.rs
 └── math.rs
```

- Assuming the the files `main.rs` and `math.rs` has following codes.

```rust
// main.rs
mod math;

fn main() {
    math::add(2, 3);
}

// math.rs
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}
```

> [!NOTE]
> Rust automatically links files

### Folder Modules

```bash
src/
 ├── main.rs
 └── math/
     ├── mod.rs
     └── advanced.rs
```

- Assuming the the files `math/mod.rs` and `math/advanced.rs` has following codes.

```rust
// math/mod.rs
pub mod advanced;

// math/advanced.rs
pub fn square(x: i32) -> i32 {
    x * x
}
```

- Can be accessed with `math::advanced::square(5);`

### Modern Rust Note

- Instead of mod.rs, you can use:

```bash
math/
 ├── mod.rs # (old)
 ├── math.rs # (new style)
```

### Visibility Rules

- To access hello:
  - `inner` must be `pub`
  - `hello` must be `pub`

```rust
mod outer {
    pub mod inner {
        pub fn hello() {}
    }
}
```

> [!NOTE]
> Rule
>
> Visibility must be public all the way down

### Module Questions

- Why are modules private by default?
- How does Rust organize modules internally (tree concept)?
- Difference between inline modules and file-based modules?
- Why must visibility be public “all the way down”?

## Paths (use, crate, self, super)

### What is a Path?

- A path = how you locate something in the module tree
- Example:

```rust
crate::math::add
```

### Absolute vs Relative Paths

#### Absolute Path

- Starts from crate root:

```rust
crate::math::add();
```

#### Relative Path

- Starts from current module:

```rust
math::add();
```

- Rule

| Type     | Starts From    |
| -------- | -------------- |
| Absolute | crate root     |
| Relative | current module |

### Importing Modules vs Functions

```rust
// Import function
use crate::math::add;


// Import module
use crate::math;

math::add(2, 3);
```

- Choose based on requirements, project structure and readability.

### Keywords

#### `use` Keyword

```rust
// Instead of 
crate::math::add(2, 3);

// You can write
use crate::math::add;

fn main() {
    add(2, 3);
}
```

- `Cleaner` and more `readable`.

#### `self` Keyword

- Imports:
  - module `math`
  - function `add`

```rust
use crate::math::{self, add};
```

#### `super` Keyword

- Referes to parent module
- `super` = go up one level

```rust
mod parent {
    pub fn greet() {}

    mod child {
        use super::greet;

        pub fn call() {
            greet();
        }
    }
}
```

#### `crate` Keyword

- Refers to root of current crate
- Always absolute inside your crate

```rust
use crate::math::add;
```

### Renaming Imports (`as`)

```rust
// import as in the following manner
use crate::math::add as sum;

// Now when you call add you can use sum:
sum(2, 3);
```

### `Nested` and `Global` Imports

```rust
// Nested import = Cleaner approach to imports and complies only necessary things.
use crate::math::{add, multiply};

// Global import = Imports everything in the module.
use crate::math::*;
```

> [!WARNING]
> Avoid in large codebases:
>
> Can create confusion and name collisions with Global imports.

### Path Questions

- Difference between absolute and relative paths?
- When should you use use?
- What does super do and when is it useful?
- Why is use crate::... preferred in many cases?
