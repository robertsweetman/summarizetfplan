use std::{fs, path};
use clap::Parser;
use serde_json::Value;

/// A simple CLI tool to summarize Terraform plan files
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]    
struct Args {
    /// Path to the Terraform plan file
    path: String
}

fn parse_plan(path: &str) -> Result<Value, Box<dyn std::error::Error>> {
    let contents = fs::read_to_string(path)?;
    let plan: Value = serde_json::from_str(&contents)?;
    Ok(plan)
}

fn main() {
    let args = Args::parse();
    let plan_output = parse_plan(&args.path).expect("Failed to parse plan file");
    let hello = plan_output["Hello"].as_str().unwrap_or("");
    

    println!("{}", args.path);
    println!("{}", plan_output);
    println!("{}", hello);
}
