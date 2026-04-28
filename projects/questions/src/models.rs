use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Serialize, Deserialize, Debug)]
pub struct PrimeReport {
    pub input: u64,
    pub primes: Vec<u64>,
    pub count: usize,
    pub largest: Option<u64>,
    pub digit_frequency: HashMap<char, usize>,
}

#[derive(Serialize)]
#[serde(untagged)]
pub enum AnalysisResult {
    Success(PrimeReport),
    Error { error: String },
}
