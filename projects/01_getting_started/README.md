# Getting Started with Rust

## Goal

- By the end of this session, you should:
  - Understand what Rust is.
  - Install everything properly (no “it works on my machine”)
  - Understand cargo like it’s your personal assistant
  - Know what Cargo.toml actually does (not just “it exists”)

## What is Rust?

- Rust is:
  - A systems programming language
  - Focused on memory safety WITHOUT garbage collection
  - Designed to replace C/C++ in many use cases

> [!NOTE]
> You get performance like C++ But fewer chances of accidentally destroying your own app (or server… or company…, in short lesser oops...!)

## Why Rust Exists

- Let’s be brutally honest:

| Problem            | Other Languages            | Rust                |
| ------------------ | -------------------------- | ------------------- |
| Memory safety      | Manual (C/C++) → bugs      | Compile-time safety |
| Performance        | High in C/C++              | Same level          |
| Garbage Collection | Java, Python (slow pauses) | No GC               |
| Concurrency        | Painful                    | Built-in safe       |

> [!TIP]
> Rust forces correctness at compile time. Which means, you suffer early… but sleep peacefully later.

## Rust Installation

### Windows

1. Download the [rustup-init.exe](https://win.rustup.rs/) file.

2. Run the file and follow the onscreen instructions.

3. Open a new command prompt and run `rustup default stable-x86_64-pc-windows-msvc`.

4. Run `rustup update`.

### Linux

1. Open a terminal.

2. Run `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh`.

3. Run `source $HOME/.cargo/env`.

4. Run `rustup default stable`.

5. Run `rustup update`.

### MacOS

1. Open a terminal.

2. Run `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh`.

3. Run `source $HOME/.cargo/env`.

4. Run `rustup default stable`.

5. Run `rustup update`.

## Rust Editor

### Visual Studio Code

1. Install [Visual Studio Code](https://code.visualstudio.com/).

2. Install the [Rust](https://marketplace.visualstudio.com/items?itemName=1YiB.rust-bundle) extension.

3. Open a new terminal and run `code .` This will open the current directory in Visual Studio Code.

4. Open the command palette and run `Rust: Select Workspace Configuration File`.

5. Select `Cargo.toml` as the configuration file.

6. Open the command palette and run `Rust: Analyzer Status`.

7. If the status is `Analysis Required`, run `Rust: Run Analysis`.

8. If the status is `Analysis Not Required`, run `Rust: Run`.

## Cargo — Your New Best Friend

- Cargo is NOT optional. It is:
  - Build system
  - Dependency manager
  - Project manager
  - Testing tool
  - Formatter
  - Everything

> [!WARNING]
> If you ignore Cargo… Rust will ignore you back.

### Creating and Running a Project

- Create First Project

```bash
cargo new hello_rust
cd hello_rust
```

- Structure

```bash
hello_rust/
 ├── Cargo.toml
 └── src/
     └── main.rs
```

- Run it

```bash
cargo run
```

> [!TIP]
>
> ```bash
> # faster commands
> cargo build       # compile only
> cargo run         # compile + run
> cargo check       # fast compile check (no binary)
> cargo clean       # delete build files
> ```

## Cargo.toml - The Brain

- Open It:

```bash
[package]
name = "hello_rust"
version = "0.1.0"
edition = "2021"

[dependencies]
```

- What Each Thing Means
  - `[package]`
    - Basic metadata:
      - name → project name
      - version → versioning (semver)
      - edition → Rust language version
      - Use 2021 unless you enjoy pain.
  - `[dependencies]`
    - Where external libraries go.
    - Example

      ```toml
      [dependencies]
      rand = "0.8"
      ```

    - Then run

    - ```bash
      cargo build
      ```

    - Cargo will:
      - Download
      - Compile
      - Link
    - Automatically.
    - No npm chaos. No pip hell. No “works on my machine”.

## First Program

- Open `src/main.rs` you will find the following code:

```rust
fn main() {
    println!("Hello, world!");
}
```

- First Program Breakdown
  - `fn main()`
    - Entry point of program
    - Must exist
    - Program starts here

  - `println!`
    - Macro (not a function)
    - `!` means macro
    - Handles formatting

  - `Hello, world!`
    - String literal
    - Stored in binary

> [!TIP]
> No unused variables, No undefined behavior tolerated

## Task

- Create a new project
- Modify `src/main.rs` to print `Hello, Rust!`
- run `cargo run`
- Add a new dependency
- run `cargo build`

## Questions

- What is Cargo and why is it important?
- Difference between `cargo run` and `cargo check`?
- Why does `println!` have `!`?
- What is `Cargo.toml` actually doing?
