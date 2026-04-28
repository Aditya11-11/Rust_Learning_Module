use wasm_bindgen::prelude::*;
use web_sys::console;

// This runs automatically when WASM loads
#[wasm_bindgen(start)]
pub fn main() {
    console::log_1(&"🚀 WASM Binary Started!".into());

    let result = fibonacci(10);
    console::log_1(&format!("Fibonacci(10) = {}", result).into());
}

// Internal logic (not exposed)
fn fibonacci(n: u32) -> u32 {
    match n {
        0 => 0,
        1 => 1,
        _ => fibonacci(n - 1) + fibonacci(n - 2),
    }
}