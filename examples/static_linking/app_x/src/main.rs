//! Application X - The main application that uses config Y
//! 
//! This demonstrates:
//! 1. Fast incremental compilation when only config_y changes
//! 2. Full compile-time type checking
//! 3. Fail-fast validation at startup

use btccl::Checkable;
use config_y::{create_config, semantic_checks};

fn main() {
    println!("=== Application X with Config Y ===\n");
    
    // Load the configuration (statically linked at compile time)
    let config = create_config();
    
    println!("Loaded configuration:");
    println!("  {}", config.debug_info());
    println!();
    
    // FAIL FAST: Run all validations at startup
    println!("Running validation checks...");
    
    // Step 1: Basic validation (from the Checkable trait)
    match config.validate() {
        Ok(()) => println!("✓ Basic validation passed"),
        Err(e) => {
            eprintln!("✗ Basic validation FAILED:");
            eprintln!("  {}", e);
            eprintln!("\nConfiguration is invalid. Exiting.");
            std::process::exit(1);
        }
    }
    
    // Step 2: Semantic checks (business logic)
    match semantic_checks(&config) {
        Ok(()) => println!("✓ Semantic checks passed"),
        Err(errors) => {
            eprintln!("✗ Semantic checks FAILED:");
            for error in errors {
                eprintln!("  - {}", error);
            }
            eprintln!("\nConfiguration has semantic errors. Exiting.");
            std::process::exit(1);
        }
    }
    
    println!("\n✓ All validation passed! Starting application...\n");
    
    // Now run the actual application with validated config
    run_application(&config);
}

fn run_application(config: &config_y::ConfigY) {
    println!("Application running with configuration:");
    println!("  Max connections: {}", config.max_connections);
    println!("  Timeout: {} seconds", config.timeout_seconds);
    println!("  Allowed hosts:");
    for host in &config.allowed_hosts {
        println!("    - {}", host);
    }
    println!("  TLS enabled: {}", config.enable_tls);
    
    println!("\n[Application would continue running here...]");
    println!("Press Ctrl+C to exit");
    
    // Simulate some work
    std::thread::sleep(std::time::Duration::from_secs(2));
    
    println!("\nApplication completed successfully!");
}

