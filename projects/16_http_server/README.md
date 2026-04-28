# HTTP Server (AXUM)

## What is AXUM?

- Axum = async web framework built on Tokio + Tower

- Why Axum?
  - Type-safe routing
  - Uses Rust’s type system heavily
  - Async-first
  - Clean and composable

## Add Dependencies

```toml
[dependencies]
<!-- HTTP Layer -->
axum = "0.7"
<!-- async runtime -->
tokio = { version = "1", features = ["full"] }
```

## Minimal HTTP Server

```rust
use axum::{ routing::get, Router, };

async fn hello() -> &'static str { "Hello, World!" }

#[tokio::main]
async fn main() {
    let app = Router::new().route("/", get(hello));

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await.unwrap();

    axum::serve(listener, app).await.unwrap();
}
```

- What this does?

| Part          | Meaning        |
| ------------- | -------------- |
| `Router`      | defines routes |
| `get(hello)`  | handler        |
| `async fn`    | async handler  |
| `tokio::main` | async runtime  |

## Routing

- Each Route maps to a Handler

```rust
Router::new()
    .route("/", get(root))
    .route("/user", get(user))
```

## Path Parameters

```rust
use axum::extract::Path;

async fn user(Path(id): Path<u32>) -> String {
    format!("User {}", id)
}
```

```rust
.route("/user/:id", get(user))
```

- `/user/10` -> `User 10`

## JSON Handling

- Auto:
  - Deserialize request
  - Serialize response

```rust
use axum::{Json, extract::Json};
use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize)]
struct User {
    name: String,
}

async fn create_user(Json(user): Json<User>) -> Json<User> {
    Json(user)
}
```

## State Sharing (Arc + Mutex)

- Shared Across Handlers

```rust
use std::sync::{Arc, Mutex};

struct AppState {
    counter: Mutex<i32>,
}


let state = Arc::new(AppState {
    counter: Mutex::new(0),
});
```

> [!NOTE]
> Real-world pattern:
>
> Mutex: `Arc<Mutex<T>>`
>
> ARC: `Arc<RwLock<T>>`

## Middleware

- Used for:
  - Authentication
  - Logging
  - Error Handling
  - CORS
  - etc.

```rust
use axum::middleware;
```

## Error Handling in Axum

- Works seamlessly with rust's `Result`

```rust
use axum::http::StatusCode;

async fn handler() -> Result<&'static str, StatusCode> {
    Ok("All good")
}
```

## HTTP Server Questions

- What is the difference between `get` and `post`?
- What is the difference between `put` and `patch`?
- What is the difference between `Delete` aand `Soft-Delete`?
- Why does Axum require async functions?
- What is Tokio and what role does Tokio play?
- How does Axum use traits + generics internally?
- Why is `Arc<Mutex<T>>` commonly used in web servers?
- How is `Arc<RWLock<T>>` better than `Arc<Mutex<T>>` and still not commonly used in web servers?
