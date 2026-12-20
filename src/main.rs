use std::fs;
use clap::Parser;

/// A simple CLI tool to summarize Terraform plan files
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]    
struct Args {
    /// Path to the Terraform plan file
    path: String
}



fn main() {
    let args = Args::parse();
    let plan_output = fs::read_to_string(&args.path).expect("Failed to read plan file");
    


    println!("{}", args.path);
    println!("{}", plan_output);
}
