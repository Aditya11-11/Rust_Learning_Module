use wasm_bindgen::prelude::*;

mod math;
mod utils;
mod models;

use math::*;
use models::User;

#[wasm_bindgen]
pub fn calculate_score(a: i32, b: i32) -> i32 {
    add(a, b) * 2
}

#[wasm_bindgen]
pub fn create_user(name: String, age: u8) -> JsValue {
    let user = User::new(name, age);
    serde_wasm_bindgen::to_value(&user).unwrap()
}