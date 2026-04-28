use std::collections::HashSet;

/// Generates unique permutations of varying lengths from a set of digits using backtracking.

pub fn generate_permutations(
    digits: &[u32],
    current_num: u64,
    used: &mut Vec<bool>,
    results: &mut HashSet<u64>,
    depth: usize,
    max_depth: usize,
) {
    // MOST  possible depth for rec
    if depth > 0 {
        results.insert(current_num);
    }

    if depth >= max_depth {
        return;
    }

    for i in 0..digits.len() {
        if !used[i] {
            used[i] = true;
            // recurcen add move
            let next_num = current_num * 10 + (digits[i] as u64);
            generate_permutations(digits, next_num, used, results, depth + 1, max_depth);
            used[i] = false; // Backtrack: make the digit available again for other paths.
        }
    }
}