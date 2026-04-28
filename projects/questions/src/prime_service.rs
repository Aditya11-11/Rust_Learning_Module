use std::collections::{HashMap, HashSet};
use crate::models::{AnalysisResult, PrimeReport};
use crate::config::{PRIME_CACHE, MAX_DIGITS};
use crate::utils::generate_permutations;

/// Checks if a number is prime, using a cache for performance.1
pub fn is_prime(n: u64) -> bool {
    if n <= 1 { return false; }
    if n <= 3 { return true; }
    if n % 2 == 0 || n % 3 == 0 { return false; }

    // Check cache first
    {
        let cache = PRIME_CACHE.read().unwrap();
        if let Some(&result) = cache.get(&n) {
            return result;
        }
    }

    // Trial division
    let mut i = 5;
    let mut result = true;
    while i * i <= n {
        if n % i == 0 || n % (i + 2) == 0 {
            result = false;
            break;
        }
        i += 6;
    }

    // Update cache
    let mut cache = PRIME_CACHE.write().unwrap();
    cache.insert(n, result);
    result
}

/// Analyzes an input string to find all prime permutations of its digits.
pub fn analyze_prime_vault(input_str: &str, depth_limit: Option<usize>) -> AnalysisResult {
    let input_trimmed = input_str.trim();
    
    // Validate input length
    if input_trimmed.len() > MAX_DIGITS {
        return AnalysisResult::Error {
            error: "Input exceeds 10 digits limit".to_string(),
        };
    }

    // Parse input as a number
    let input_num: u64 = match input_trimmed.parse() {
        Ok(n) => n,
        Err(_) => return AnalysisResult::Error { error: "Please enter a valid positive integer".to_string() },
    };

    // Extract digits
    let digits: Vec<u32> = input_trimmed
        .chars()
        .filter_map(|c| c.to_digit(10))
        .collect();

    // Determine max depth: min(digits.len(), depth_limit if provided)
    let actual_max_depth = match depth_limit {
        Some(limit) => std::cmp::min(digits.len(), limit),
        None => digits.len(),
    };

    let mut found_permutations = HashSet::new();
    let mut used_flags = vec![false; digits.len()];
    
    // Generate all numeric combinations
    generate_permutations(
        &digits,
        0,
        &mut used_flags,
        &mut found_permutations,
        0,
        actual_max_depth,
    );

    // Filter for primes and sort them
    let mut primes: Vec<u64> = found_permutations
        .into_iter()
        .filter(|&n| is_prime(n))
        .collect();
    primes.sort_unstable();

    // Calculate analytics
    let largest = primes.iter().max().cloned();
    let mut digit_frequency = HashMap::new();
    for p in &primes {
        for char_digit in p.to_string().chars() {
            *digit_frequency.entry(char_digit).or_insert(0) += 1;
        }
    }

    AnalysisResult::Success(PrimeReport {
        input: input_num,
        count: primes.len(),
        primes,
        largest,
        digit_frequency,
    })
}
