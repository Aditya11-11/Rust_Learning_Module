use std::collections::HashMap;
use std::sync::RwLock;
use lazy_static::lazy_static;

// for defining max dept
pub const MAX_DIGITS: usize = 10;

lazy_static! {
    /// A global cache to store NO. CHECKED
    pub static ref PRIME_CACHE: RwLock<HashMap<u64, bool>> = RwLock::new(HashMap::new());
}