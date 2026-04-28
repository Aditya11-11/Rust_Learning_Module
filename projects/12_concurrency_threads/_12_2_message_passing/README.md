# Message Passing

## Channels (std::sync::mpsc)

- What is Message Passing?
  - Instead of sharing data:
    - Threads communicate by sending messages

> [!TIP]
> Do not communicate by sharing memory, Communicate by passing messages

### Basic Channel

```rust
use std::sync::mpsc;

let (tx, rx) = mpsc::channel(); // tx -> sender, rx -> receiver
```

### Sending Data

```rust
tx.send(5).unwrap();
```

### Receiving Data

```rust
let val = rx.recv().unwrap();
println!("{}", val);
```

- `recv()` blocks until value arrives

## Using with Threads

```rust
use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel();

    thread::spawn(move || {
        tx.send("Hello from thread").unwrap();
    });

    let msg = rx.recv().unwrap();

    println!("{}", msg);
}
```

- Safe communication
- No shared state needed

- Why this is powerful
  - No locks
  - No race conditions
  - No borrowing headaches

## Multiple Producers, Single Consumer (mpsx)

```rust
let (tx, rx) = mpsc::channel();

let tx1 = tx.clone();

thread::spawn(move || {
    tx.send("Thread 1").unwrap();
});

thread::spawn(move || {
    tx1.send("Thread 2").unwrap();
});
```

## Iterating Over Receiver

```rust
for msg in rx {
    println!("{}", msg);
}
```

> [!NOTE]
> Automatically ends when all senders are dropped

## Non-Blocking Receive

```rust
match rx.try_recv() {
    Ok(val) => println!("{}", val),
    Err(_) => println!("No data"),
}
```

## Sending Ownership

```rust
let s = String::from("hello");

tx.send(s).unwrap();

// println!("{}", s); moved
```

## Channel vs Mutex

| Feature       | Channel         | Mutex            |
| ------------- | --------------- | ---------------- |
| Communication | message passing | shared memory    |
| Complexity    | simpler         | harder           |
| Safety        | high            | depends on usage |
| Use case      | task pipelines  | shared state     |

## When to Use What?

- Use Channels when:
  - Passing data between threads
  - Task pipelines
  - Producer-consumer

- Use Mutex / RwLock when:
  - Shared state must exist
  - Multiple threads need access to same data

## Message Passing Questions

- What problem do channels solve compared to Mutex?
- Why does `send()` move ownership?
- What happens when all senders are dropped?
- Difference between `recv()` and `try_recv()`
