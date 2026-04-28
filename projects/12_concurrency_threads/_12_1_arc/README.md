# ARC (Atomic Reference Counting), Mutex, RwLock, OneCell

## ARC

### Problem: Sharing Data Between Threads

- This Fails

```rust
use std::thread;

fn main() {
    let v = vec![1, 2, 3];

    for _ in 0..3 {
        thread::spawn(move || {
            println!("{:?}", v);
        });
    }
}
```

- Why you ask?
  - v is moved into first thread
  - No value left for others

- Problem
  - Multiple threads need access to same data
  - Ownership model says: Pick one owner

### Solution: `Arc<T>`

- What is `Arc<T>`?
  - A thread-safe reference-counted pointer

```rust
use std::sync::Arc;
```

> [!TIP]
> Multiple Owners accross threads, safely...!

### Basic Usage

```rust
use std::sync::Arc;
use std::thread;

fn main() {
    let v = Arc::new(vec![1, 2, 3]);

    let mut handles = vec![];

    for _ in 0..3 {
        let v_clone = Arc::clone(&v);

        let handle = thread::spawn(move || {
            println!("{:?}", v_clone);
        });

        handles.push(handle);
    }

    for h in handles {
        h.join().unwrap();
    }
}
```

- Key Idea
  - `Arc::clone()` does NOT copy data, It increments reference count.

### Why “Atomic”?

- Reference count updates must be thread-safe
- Without atomic:
  - Two threads update count → race condition
- Arc uses atomic operations
- Rule
  - Use `Rc<T>` → single-threaded
  - Use `Arc<T>` → multi-threaded

### Ownership Model with Arc

```rust
let a = Arc::new(10);
let b = Arc::clone(&a);
let c = Arc::clone(&a);
```

- All points to same data.

- Data dropped only when:
  - last reference is dropped

### Reference Count

| Operation  | Count |
| ---------- | ----- |
| `Arc::new` | 1     |
| clone      | +1    |
| drop       | -1    |

### Important Limitation

```rust
let data = Arc::new(vec![1, 2, 3]);

// ❌ cannot mutate
data.push(4);
```

- `Arc<T>` gives shared ownership, NOT mutability

- Rule
  - `Arc<T>` = shared read-only access

### Want mutation?

- You need:
  - `Mutex<T>`
  - `RwLock<T>`

### ARC Questions

- What problem does `Arc<T>` solve?
- Why is it atomic?
- Difference between `Rc<T>` and `Arc<T>`
- Why can’t you mutate data inside `Arc<T>`?

## Mutex

### Problem: Shared + Mutable Data

- We already saw:

- `Arc<T>` -> shared ownership
- But -> no mutation

- What if multiple threads need to modify shared data?
  - Solution: `Mutex<T>`

### What is a Mutex?

- Mutual Exclusion Lock
- Only ONE thread can access data at a time

> [!TIP]
> One key, one room — everyone else waits

### Basic Example

```rust
use std::sync::Mutex;

fn main() {
    let m = Mutex::new(5);

    let mut num = m.lock().unwrap();

    *num += 1;

    println!("{}", *num);
}
```

- What is happening?
  - lock() -> acquire lock
  - returns -> MutexGuard
  - unlock happens automatically when guard goes out of scope

> [!NOTE]
> Rust uses RAII -> lock is released automatically

### Mutex + Threads (Arc + Mutex)

```rust
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let counter = Arc::new(Mutex::new(0));

    let mut handles = vec![];

    for _ in 0..5 {
        let counter = Arc::clone(&counter);

        let handle = thread::spawn(move || {
            let mut num = counter.lock().unwrap();
            *num += 1;
        });

        handles.push(handle);
    }

    for h in handles {
        h.join().unwrap();
    }

    println!("{}", *counter.lock().unwrap()); // 5
}
```

- Why this works
  - Arc -> shared ownership
  - Mutex -> safe mutation

### What is MutexGuard?

```rust
let guard = m.lock().unwrap();
```

- guard:
  - acts like `&mut T`
  - unlocks when dropped

- This prevents:
  - forgetting to unlock
  - deadlocks from bad manual handling

### Lock Poisoning ⚠️

- If a thread panics while holding lock:

```rust
let guard = m.lock(); // may return Err
```

- Mutex becomes poisoned

```rust
let guard = m.lock().unwrap(); // panic again
```

- Safer:

```rust
let guard = m.lock().unwrap_or_else(|e| e.into_inner());
```

- Why you ask?
  - Prevent using possibly inconsistent data

## RwLock (`RwLock<T>`)

### What is RwLock?

- Read-Write Lock
- Rule

| Access Type       | Allowed       |
| ----------------- | ------------- |
| Multiple readers  | Allowed       |
| One writer        | Allowed       |
| Both at same time | Not Allowed   |

- Example

```rust
use std::sync::RwLock;

fn main() {
    let lock = RwLock::new(5);

    {
        let r1 = lock.read().unwrap();
        let r2 = lock.read().unwrap();

        println!("{}", *r1);
    }

    {
        let mut w = lock.write().unwrap();
        *w += 1;
    }
}
```

> [!NOTE]
> Many reads, one writes

## OnceCell

### What is OnceCell?

- Initialize a value once, lazily, safely

```rust
use once_cell::sync::OnceCell;

static DATA: OnceCell<String> = OnceCell::new();
```

- Example

```rust
use once_cell::sync::OnceCell;

static CONFIG: OnceCell<String> = OnceCell::new();

fn main() {
    CONFIG.set("Loaded config".to_string()).unwrap();

    println!("{}", CONFIG.get().unwrap());
}
```

- Why useful?
  - Global config
  - Expensive initialization
  - Avoid unsafe static mut

> [!NOTE]
> Write once -> read forever

## Comparison

| Feature          | Mutex        | RwLock                |
| ---------------- | ------------ | --------------------- |
| Multiple readers | Not Allowed  | Allowed               |
| One writer       | Allowed      | Allowed               |
| Performance      | simple       | better for read-heavy |

## Questions

- Why do we need `Mutex<T>` if we already have `Arc<T>`?
- What is `MutexGuard` and why is it important?
- Difference between `Mutex` and `RwLock`
- What problem does `OnceCell` solve?
