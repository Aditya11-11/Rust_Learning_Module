mod config;
mod models;
mod prime_service;
mod utils;

use std::io::{self, Write};
use crate::models::AnalysisResult;
use crate::prime_service::analyze_prime_vault;

fn main() {
    print!("Enter a number to analyze: ");
    io::stdout().flush().expect("Failed to flush stdout");

    let mut input_buffer = String::new();
    if io::stdin().read_line(&mut input_buffer).is_err() {
        eprintln!("Error reading input");
        return;
    }

    print!("Enter recursion depth limit (optional, press enter to skip): ");
    io::stdout().flush().expect("Failed to flush stdout");
    
    let mut depth_buffer = String::new();
    let depth_limit = if io::stdin().read_line(&mut depth_buffer).is_ok() {
        depth_buffer.trim().parse::<usize>().ok()
    } else {
        None
    };

    // Perform the analysis
    let final_analysis = analyze_prime_vault(&input_buffer, depth_limit);

    // Format the result as JSON
    let output = match final_analysis {
        AnalysisResult::Success(report) => serde_json::to_string_pretty(&report),
        AnalysisResult::Error { .. } => serde_json::to_string_pretty(&final_analysis),
    }.unwrap_or_else(|e| format!("{{\"error\": \"Failed to serialize result: {}\"}}", e));

    println!("\nAnalysis Result:\n{}", output);
}
