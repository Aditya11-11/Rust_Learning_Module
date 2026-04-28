# Common Programming Concepts

## Data Types

- Rust is:
  - Statically typed
  - Strongly typed
- Meaning:
  - Every variable has a type
  - Rust MUST know it at compile time

## Two Categories

### Scalar Types (Primitive Types)

#### Integer

```rust
let a: i32 = 10;
let b: u32 = 20;
```

##### Types

| Type                    | Meaning            |
| ----------------------- | ------------------ |
| i8, i16, i32, i64, i128 | signed             |
| u8, u16, u32, u64, u128 | unsigned           |
| isize, usize            | architecture-based |

- If you write the following code in your program:

```rust
let x = 5; // default = i32
```

- Rust defaults to `i32`

- If you write the following code in your program:

```rust
let x: u8 = 255;
let y = x + 1; // 💥 panic in debug
```

- This will panic in release because `x` is `u8` and `y` is `i32`
  - Reason for panic:- Usually u8's wraps around (255 -> 0)

#### Float

```rust
let f1 = 2.5;      // f64 default
let f2: f32 = 3.0;
```

- Default = f64 (more precision)

#### Boolean

```rust
let is_active: bool = true;
```

- Only:
  - true
  - false
- No nonsense like JS.

#### Character

```rust
let c = 'A';
let emoji = '🔥';
```

- 4 bytes (Unicode)

### Compound Types (Structured Types)

#### Tuples

```rust
let tup = (1, 2.5, 'A');
```

- Access:

```rust
let x = tup.0;
```

- Destructuring:

```rust
let (a, b, c) = tup;
```

#### Arrays

```rust
let arr = [1, 2, 3, 4];
```

- Fixed Size

```rust
let arr: [i32; 4] = [1, 2, 3, 4];
```

- Same Values

```rust
let arr = [0; 5]; // [0,0,0,0,0]
```

- Access

```rust
let x = arr[0];
```

- Out of Bounds

```rust
arr[10]; // 💥 runtime panic
```

## Ouestions

- Why does Rust default to `i32` and `f64`?
- What happens on integer overflow in debug vs release?
- Difference between tuple and array (real explanation, not surface level)
- Why is `char` 4 bytes?
