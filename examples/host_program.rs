//! Example host program that loads plugins and runs checks

use btccl::{Checkable, HostChecker, ValidationResult, loader::PluginLoader};
use std::path::PathBuf;

/// Example host-side checker that enforces additional rules
struct HostValidator;

impl HostChecker for HostValidator {
    fn check(&self, checkable: &dyn Checkable) -> ValidationResult {
        let mut errors = Vec::new();
        
        let debug_info = checkable.debug_info();
        
        // Example: check that debug info isn't too long
        if debug_info.len() > 500 {
            errors.push(format!("Debug info too long: {} chars", debug_info.len()));
        }
        
        // You can add more sophisticated checks here
        // In a real system, you might deserialize the structure
        // or use additional trait methods to access specific fields
        
        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors)
        }
    }
}

fn main() {
    println!("=== BTCCL Dynamic Plugin Loader Demo ===\n");
    
    // Construct the path to the plugin library
    let mut plugin_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    plugin_path.push("examples/plugin_example/target/debug");
    
    // Platform-specific library name
    #[cfg(target_os = "linux")]
    plugin_path.push("libplugin_example.so");
    #[cfg(target_os = "macos")]
    plugin_path.push("libplugin_example.dylib");
    #[cfg(target_os = "windows")]
    plugin_path.push("plugin_example.dll");
    
    println!("Looking for plugin at: {}", plugin_path.display());
    
    if !plugin_path.exists() {
        eprintln!("\nERROR: Plugin not found!");
        eprintln!("Please build the plugin first:");
        eprintln!("  cd examples/plugin_example && cargo build");
        std::process::exit(1);
    }
    
    // Load the plugin
    unsafe {
        match PluginLoader::load(&plugin_path) {
            Ok(loader) => {
                println!("✓ Plugin loaded successfully!\n");
                
                let instance = loader.instance();
                println!("Type: {}", instance.type_name());
                println!("Debug: {}\n", instance.debug_info());
                
                // Run plugin-side validation
                println!("--- Running Plugin Validation ---");
                match instance.validate() {
                    Ok(()) => println!("✓ Plugin validation passed!"),
                    Err(e) => println!("✗ Plugin validation failed: {}", e),
                }
                
                // Run host-side validation
                println!("\n--- Running Host Validation ---");
                let host_checker = HostValidator;
                match host_checker.check(instance) {
                    Ok(()) => println!("✓ Host validation passed!"),
                    Err(errors) => {
                        println!("✗ Host validation failed:");
                        for error in errors {
                            println!("  - {}", error);
                        }
                    }
                }
                
                println!("\n--- Testing Other Instances ---");
                
                // Try loading other exported functions
                let lib = libloading::Library::new(&plugin_path).unwrap();
                
                // Test valid instance
                if let Ok(constructor) = lib.get::<unsafe extern "C" fn() -> Box<dyn Checkable>>(b"create_valid_instance") {
                    let valid_instance = constructor();
                    println!("\nValid Instance:");
                    println!("  Debug: {}", valid_instance.debug_info());
                    match valid_instance.validate() {
                        Ok(()) => println!("  ✓ Validation passed!"),
                        Err(e) => println!("  ✗ Validation failed: {}", e),
                    }
                }
                
                // Test invalid instance
                if let Ok(constructor) = lib.get::<unsafe extern "C" fn() -> Box<dyn Checkable>>(b"create_invalid_instance") {
                    let invalid_instance = constructor();
                    println!("\nInvalid Instance:");
                    println!("  Debug: {}", invalid_instance.debug_info());
                    match invalid_instance.validate() {
                        Ok(()) => println!("  ✓ Validation passed!"),
                        Err(e) => println!("  ✗ Validation failed: {}", e),
                    }
                }
            }
            Err(e) => {
                eprintln!("Failed to load plugin: {}", e);
                std::process::exit(1);
            }
        }
    }
    
    println!("\n=== Demo Complete ===");
}

