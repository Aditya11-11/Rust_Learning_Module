# Concurrency (Threads), Arc, Variable Lock (RwLock, OneCell), Mesage Passing

## Threads

- Thread = independent execution path

```rust
use std::thread;

fn main() {
    thread::spawn(|| {
        println!("Hello from thread!");
    });

    println!("Hello from main!");
}
```

- Problem
  - Program may exit before thread runs

- Why?
  - Main thread finishes → process ends → child thread dies

## join() (Wait for thread)

- `join()` waits for the thread to finish

```rust
use std::thread;

fn main() {
    let handle = thread::spawn(|| {
        println!("Hello from thread!");
    });

    handle.join().unwrap();
}
```

> [!NOTE]
> spawn → fire
>
> join → wait

### Moving Data into Threads

```rust
use std::thread;

fn main() {
    let v = vec![1, 2, 3];

    thread::spawn(|| {
        println!("{:?}", v); //  error
    });
}
```

- Why error you ask?
  - Closure needs 'static lifetime, v is owned by main thread

- Fix with `move`
  - Ownership is transferred to the thread

    ```rust
    use std::thread;

    fn main() {
        let v = vec![1, 2, 3];

        thread::spawn(move || {
            println!("{:?}", v);
        });
    }
    ```

> [!NOTE]
> Threads require 'static data (or owned data)

### Returning Values from Threads

- Threads can return values

```rust
use std::thread;

fn main() {
    let handle = thread::spawn(|| {
        42
    });

    let result = handle.join().unwrap();

    println!("{}", result);
}
```

### Multiple Threads

```rust
use std::thread;

fn main() {
    let mut handles = vec![];

    for i in 0..5 {
        let handle = thread::spawn(move || {
            println!("Thread {}", i);
        });

        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }
}
```

- Each thead owns its own data (thanks to `move`)

### Thread Sleep

```rust
use std::thread;
use std::time::Duration;

thread::sleep(Duration::from_secs(1));
```

> [!NOTE]
> Rust prevents data races at compile time.

- You CANNOT:
  - share mutable data freely or access invalid memory

### Thread Questions

- Why do we need join()?
- Why do threads require move closures?
- What does 'static requirement mean in threads?
- Why can’t threads access local variables directly?
