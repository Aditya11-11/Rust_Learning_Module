# Generic Types

- Generic types are types that can be parameterized with other types. They are defined using angle brackets (`<>`) and can be used in function signatures, struct definitions, and enum definitions.

## What are Generics?

- Generics allow you to write code that works with multiple types
- Example (Without Generics)

    ```rust
    fn largest_i32(list: &[i32]) -> i32 {
        let mut largest = list[0];

        for &item in list {
            if item > largest {
                largest = item;
            }
        }

        largest
    }
    ```

- Now duplicate for `f64`, `u32`, etc. -> annoying

### With Generics

- This will NOT compile yet

    ```rust
    fn largest<T>(list: &[T]) -> T {
        let mut largest = list[0];

        for &item in list {
            if item > largest {
                largest = item;
            }
        }

        largest
    }
    ```

  - Why you ask?
    - Rust says: How do I know T supports comparison?

  - We need constraints (traits)

## Generic Type Parameters

- T = Placeholder for any type

    ```rust
    fn example<T>(value: T) {
        println!("Got a value");
    }
    ```

## Generics in Structs

```rust
struct Point<T> {
    x: T,
    y: T,
}

// Usage
let p1 = Point { x: 5, y: 10 };
let p2 = Point { x: 1.0, y: 2.0 };
```

## Multiple Types

```rust
struct Point<T, U> {
    x: T,
    y: U,
}

// Usage
let p = Point { x: 5, y: 4.0 };
```

## Generics in Methods

```rust
impl<T> Point<T> {
    fn x(&self) -> &T {
        &self.x
    }
}
```

## Why Generics are Powerful?

- Without generics:
  - Code duplication
  - Hard to maintain

- With generics:
  - Reusable
  - Type-safe
  - Zero runtime cost

> [!NOTE]
> Zero-Cost Abstraction
>
> Generics are compiled into concrete types (monomorphization)
>
> Meaning:
>
>> largest`<i32>()` & largest`<f64>()` are compiled separately

## Generics Questions

- What problem do generics solve?
- Why does generic `largest<T>` fail?
- What is monomorphization?
- Why are generics zero-cost in Rust?
