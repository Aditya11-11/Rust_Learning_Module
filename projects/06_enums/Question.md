# Problem: Prime Permutation Analyzer (Rust Edition)

## User Story

- You are building a secure numeric analysis tool for a fictional system called PrimeVault.

- PrimeVault receives a number and:
  - Breaks it into digits
  - Generates all unique permutations of those digits
  - Filters only prime numbers
  - Tracks analytics like:
    - Count of primes
    - Largest prime
    - Frequency of digits used

- Finally, it outputs a structured JSON report.

## Requirements

- Input
  - Read an integer from user
- Core Logic
  - Extract digits
  - Generate all permutations
  - Convert permutations to numbers
  - Filter prime numbers only

## Instructions

- Dynamic Recursion Depth Limit
  - Max depth = number of digits OR user-defined limit (whichever is smaller)
- Use Mutex / RwLock (even in single-thread)
- Reject Input > 10 Digits
  - As factorial growth is not your friend:
    - 10! = 3,628,800 permutations (already borderline)
    - 11! = welcome to regret

## Rust Concepts (Mandatory Usage)

| Concept                  | Where they use it              |
| ------------------------ | ------------------------------ |
| Variables / Mutability   | Building permutations          |
| Control Flow             | Prime checking, recursion      |
| Functions                | Prime check, permutation logic |
| Ownership / Borrowing    | Passing arrays efficiently     |
| Structs                  | Final report                   |
| Enums + Pattern Matching | Result handling                |
| Serde JSON               | Output serialization           |
| Static / Lazy Static     | Cache prime checks             |

## Case Input and Outputs

### input

    ```bash
    325
    ```

### Output

    ```json
    {
        "input": 325,
        "primes": [2, 3, 5, 23, 53, 523],
        "count": 6,
        "largest": 523,
        "digit_frequency": {
            "2": 2,
            "3": 3,
            "5": 2
        }
    }
    ```

### Input Error Case

    ```bash
    12345678901
    ```

### Output Error Case

    ```json
    {
        "error": "Input exceeds 10 digits limit"
    }
    ```

## Bonus Ponts if this is where you don't sweat a bit in the question

- Remove duplicate permutations (233 case)
- Cache prime results using lazy_static
- Return results using an enum
