# Lazy static and static variable

## Lazy Static (Classic Approach)

### Steps to implement Lazy Static

1. Add dependency

    ```toml
    lazy_static = "1.4"
    ```

2. Use it

    ```rust
    use lazy_static::lazy_static;

    lazy_static! {
        static ref DATA: String = String::from("Hello");
    }
    ```

- Now:
  - Initialized at runtime (first use)
  - Still globally accessible

- What is static ref?
  - Not a real Rust keyword
  - Macro-generated safe wrapper
