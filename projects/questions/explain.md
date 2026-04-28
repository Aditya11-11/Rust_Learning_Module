# Project Explanation: Prime Vault Analysis

This document provides a line-by-line breakdown of the "Questions" project, a Rust application designed to analyze prime permutations of a given number's digits.

---

## 1. Project Configuration: `Cargo.toml`

The `Cargo.toml` file defines the project metadata and its dependencies.

| Line | Content | Explanation (What, How, When) |
| :--- | :--- | :--- |
| 1 | `[package]` | **What:** Starts the package configuration section. |
| 2 | `name = "Questions"` | **How:** Sets the project name. Used when compiled or published. |
| 3 | `version = "0.1.0"` | **When:** Tracks the project version. Initial version is 0.1.0. |
| 4 | `edition = "2024"` | **What:** Specifies the Rust language edition (2024). |
| 6 | `[dependencies]` | **How:** Starts the list of external libraries required by the project. |
| 7 | `serde = { version = "1.0", features = ["derive"] }` | **What:** A framework for serializing/deserializing Rust data structures (e.g., to JSON). The `derive` feature allows us to use `#[derive(Serialize)]`. |
| 8 | `serde_json = "1.0"` | **How:** Provides JSON support for `serde`. Used at the end of the analysis to print the result. |
| 9 | `lazy_static = "1.4"` | **When:** Used for defining static variables that require code execution to initialize (like our global cache). |

---

## 2. Global Configuration: `src/config.rs`

This file handles global constants and state.

| Line | Content | Explanation (What, How, When) |
| :--- | :--- | :--- |
| 1 | `use std::collections::HashMap;` | **What:** Imports the `HashMap` type for keyed storage. |
| 2 | `use std::sync::RwLock;` | **How:** Imports `RwLock`, a synchronization primitive that allows multiple readers or one writer at a time. Essential for thread-safe caching. |
| 3 | `use lazy_static::lazy_static;` | **What:** Imports the `lazy_static` macro. |
| 6 | `pub const MAX_DIGITS: usize = 10;` | **What:** A constant defining the maximum length of input allowed. **Why:** To prevent long-running computations. |
| 8-11 | `lazy_static! { ... }` | **How:** Initializes the `PRIME_CACHE` safely at runtime. |
| 10 | `pub static ref PRIME_CACHE: ...` | **What:** A global, thread-safe cache used to store whether a number is prime (`true`/`false`). |

---

## 3. Data Models: `src/models.rs`

Defines the structure of the data processed and returned by the app.

| Line | Content | Explanation (What, How, When) |
| :--- | :--- | :--- |
| 1 | `use serde::{Deserialize, Serialize};` | **What:** Imports macros to make structs JSON-compatible. |
| 4 | `#[derive(Serialize, Deserialize, Debug)]` | **How:** Automatically generates code to convert `PrimeReport` to/from JSON. |
| 5 | `pub struct PrimeReport { ... }` | **What:** The final data structure containing the input number, discovered primes, their count, the largest one, and digit frequencies. |
| 13-18 | `pub enum AnalysisResult { ... }` | **What:** A "Result" type represent either a successful analysis (`Success`) or an error message (`Error`). |
| 14 | `#[serde(untagged)]` | **How:** Instructs `serde` to serialize the enum without wrapping it in a tag, keeping the JSON output clean. |

---

## 4. Utility Logic: `src/utils.rs`

Contains the permutation generation logic.

| Line | Content | Explanation (What, How, When) |
| :--- | :--- | :--- |
| 3 | `/// Generates unique permutations...` | **What:** Documentation for the recursive backtracking function. |
| 5-12 | `pub fn generate_permutations(...)` | **How:** A recursive function that explores all possible combinations of the input digits. |
| 14-16 | `if depth > 0 { results.insert(current_num); }` | **When:** Saves the number built so far into the results set (avoiding the number 0 if it's the start). |
| 18-20 | `if depth >= max_depth { return; }` | **What:** Base case for recursion to stop once the desired depth/length is reached. |
| 22-30 | `for i in 0..digits.len() { ... }` | **How:** Loops through each digit, marks it as used, recurses to append the next digit, and then mark it as unused (Backtracking). |

---

## 5. Prime Service Logic: `src/prime_service.rs`

The "brain" of the application.

| Line | Content | Explanation (What, How, When) |
| :--- | :--- | :--- |
| 7-35 | `pub fn is_prime(n: u64) -> bool { ... }` | **What:** Efficiently checks if `n` is a prime number. |
| 13-18 | `let cache = PRIME_CACHE.read().unwrap();` | **How:** Checks the global cache first to avoid re-calculating known primes. |
| 21-29 | `while i * i <= n { ... }` | **How:** Trial division algorithm (checking divisors up to the square root of `n`). |
| 32-33 | `let mut cache = PRIME_CACHE.write().unwrap();` | **When:** Stores the result in the cache for future use. |
| 38 | `pub fn analyze_prime_vault(...)` | **What:** Orchestrates the entire process from input validation to reporting. |
| 42-46 | `if input_trimmed.len() > MAX_DIGITS` | **Why:** Returns an error if the input string is too long. |
| 61-64 | `let actual_max_depth = ...` | **How:** Sets the limit on how many digits are used in permutations. |
| 70-77 | `generate_permutations(...)` | **When:** Calls the utility function to find all possible number combinations. |
| 81-83 | `.filter(|&n| is_prime(n))` | **What:** Filters out all non-prime numbers from the permutations found. |
| 88-93 | `for char_digit in p.to_string().chars() ...` | **How:** Counts how many times each digit (0-9) appears across all found primes. |

---

## 6. Entry Point: `src/main.rs`

Manages user interaction.

| Line | Content | Explanation (What, How, When) |
| :--- | :--- | :--- |
| 1-4 | `mod config; mod models; ...` | **What:** Declares the other files as modules so their code can be used here. |
| 10 | `fn main() { ... }` | **What:** The starting point of the program. |
| 11-18 | `io::stdin().read_line(&mut input_buffer)` | **How:** Asks the user for a number and reads it into a string. |
| 20-28 | `depth_buffer.trim().parse::<usize>().ok()` | **When:** Optionally aske for a recursion depth limit (how many digits to combine). |
| 31 | `let final_analysis = analyze_prime_vault(...)` | **How:** Calls the service to perform the math. |
| 34-37 | `serde_json::to_string_pretty(&report)` | **What:** Converts the Result into a pretty-printed JSON string. |
| 39 | `println!("\nAnalysis Result:\n{}", output);` | **When:** Final step: displays the result to the user. |
