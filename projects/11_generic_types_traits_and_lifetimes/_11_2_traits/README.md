# Traits

- Traits in Rust are a way to define shared behavior between different types. A trait can be thought of as a collection of methods defined for a particular type. They allow you to define functionality that a type must provide in order to be considered an implementation of the trait. This is Rust's version of interfaces (in languages like Java or C#) or type classes (in Haskell).

## Rules for Traits

- Defining a Trait: A trait defines a set of methods that a type must implement. Some methods can have default implementations, while others must be implemented by the type.

- Implementing a Trait: Types implement traits using the impl keyword followed by the trait and the type. Once a type implements a trait, it can use the methods defined by the trait.

- Trait Bounds: Traits can be used as constraints for generic types, allowing you to specify that a type must implement a certain trait for it to be used in a function or struct.

- Multiple Traits: A type can implement multiple traits, allowing it to use multiple behaviors.

- Trait Objects: Traits can be used as types, allowing for dynamic dispatch (runtime polymorphism) when you don’t know the exact type at compile time.

- Orphan Rule: In Rust, you can only implement a trait for a type if either the trait or the type is defined in the current crate (module). This prevents conflicts when multiple external crates are involved.

## What is a Trait?

- A trait defines behavior that types can implement

```rust
trait Speak {
    fn speak(&self);
}
```

- Any type implementing `Trait` must define the `speak() method`

## Implementing a Trait

- Same Behavior -> Different Implementations

```rust
struct Dog;

impl Speak for Dog {
    fn speak(&self) {
        println!("Woof");
    }
}
```

```rust
struct Cat;

impl Speak for Cat {
    fn speak(&self) {
        println!("Meow");
    }
}
```

## Using a Trait

```rust
fn main() {
    let d = Dog;
    d.speak();
}
```

## Traits as function parameters

- Generic Constraints

```rust
fn make_sound<T: Speak>(animal: T) {
    animal.speak();
}
```

- Shorter syntax

```rust
fn make_sound(animal: impl Speak) {
    animal.speak();
}
```

- Rules

| Syntax       | Use                |
| ------------ | ------------------ |
| `<T: Trait>` | multiple uses of T |
| `impl Trait` | simple cases       |

## Multiple Trait Bounds

```rust
fn process<T: Speak + Clone>(item: T) {
    // ...
}
```

## Default Implementations

- Traits can override or use default

```rust
trait Speak {
    fn speak(&self) {
        println!("Some sound");
    }
}
```

## Returning Traits

- Must return a single concrete type

```rust
fn get_animal() -> impl Speak {
    Dog
}
```

## Trait Objects (`dyn Trait`)

- Enables:
  - Different types at runtime
  - Dynamic dispatch

```rust
fn speak(animal: &dyn Speak) {
    animal.speak();
}
```

## Trait Summary

| Concept    | Meaning              |
| ---------- | -------------------- |
| Trait      | behavior definition  |
| impl Trait | constraint or return |
| dyn Trait  | runtime polymorphism |

## Traits Questions

- What problem do traits solve?
- Difference between `impl Trait` and `<T: Trait>`
- Why can’t `impl Trait` return multiple types?
- What is a trait object (`dyn Trait`) and when is it used?
