# BTCCL - Build-Time Check & Compile Load

A Rust library for dynamically loading and validating type-checked structures at runtime.

## Overview

BTCCL allows you to:
1. Define structures with basic types and enums in separate crates
2. Implement validation functions that are type-checked at compile time
3. Compile these definitions as dynamic libraries
4. Load them at runtime and execute validations
5. Run additional host-side checks on the loaded structures

## Architecture

```
┌─────────────────────────────────────┐
│  User Plugin (cdylib)               │
│  ├─ Define structures               │
│  ├─ Implement Checkable trait       │
│  └─ Export create_instance()        │
└─────────────────────────────────────┘
                 │
                 │ compile to .so/.dylib/.dll
                 ▼
┌─────────────────────────────────────┐
│  Host Program                       │
│  ├─ Load plugin with PluginLoader   │
│  ├─ Run plugin validation           │
│  └─ Run host-side checks            │
└─────────────────────────────────────┘
```

## Core Traits

### `Checkable`

The main trait that all plugin structures must implement:

```rust
pub trait Checkable: Send + Sync {
    /// Primary validation function - runs user-defined checks
    fn validate(&self) -> Result<(), String>;
    
    /// Returns the type name of this structure
    fn type_name(&self) -> &'static str;
    
    /// Optional: Returns a debug representation
    fn debug_info(&self) -> String;
}
```

### `HostChecker`

Trait for implementing host-side validation:

```rust
pub trait HostChecker {
    /// Run host-side validation on a Checkable instance
    fn check(&self, checkable: &dyn Checkable) -> ValidationResult;
}
```

## Usage

### 1. Create a Plugin

Create a new library crate:

```toml
# Cargo.toml
[package]
name = "my_plugin"
version = "0.1.0"
edition = "2021"

[dependencies]
btccl = { path = "path/to/btccl" }

[lib]
crate-type = ["cdylib"]
```

Define your structure and implement `Checkable`:

```rust
use btccl::Checkable;

#[derive(Debug)]
pub enum Status {
    Active,
    Inactive,
}

pub struct MyData {
    pub id: u64,
    pub name: String,
    pub status: Status,
}

impl Checkable for MyData {
    fn validate(&self) -> Result<(), String> {
        if self.id == 0 {
            return Err("ID cannot be zero".to_string());
        }
        if self.name.is_empty() {
            return Err("Name cannot be empty".to_string());
        }
        Ok(())
    }
    
    fn type_name(&self) -> &'static str {
        "MyData"
    }
}

#[no_mangle]
pub extern "C" fn create_instance() -> Box<dyn Checkable> {
    Box::new(MyData {
        id: 1,
        name: "Example".to_string(),
        status: Status::Active,
    })
}
```

### 2. Build the Plugin

```bash
cargo build
# Creates libmy_plugin.so (Linux), libmy_plugin.dylib (macOS), or my_plugin.dll (Windows)
```

### 3. Load and Use in Host Program

```rust
use btccl::loader::PluginLoader;

fn main() {
    unsafe {
        let loader = PluginLoader::load("path/to/libmy_plugin.so").unwrap();
        
        // Run plugin validation
        match loader.validate() {
            Ok(()) => println!("Validation passed!"),
            Err(e) => println!("Validation failed: {}", e),
        }
        
        // Access the instance
        let instance = loader.instance();
        println!("Type: {}", instance.type_name());
        println!("Info: {}", instance.debug_info());
    }
}
```

## Example

See `examples/plugin_example` for a complete plugin implementation demonstrating:
- Basic types (u64, i32, f64, bool, String)
- Enums (simple and with associated data)
- Collections (Vec<T>)
- Complex validation logic

Run the example:

```bash
# Build the plugin
cd examples/plugin_example
cargo build
cd ../..

# Run the host program
cargo run --example host_program
```

## Supported Types

Currently supports:
- ✅ Basic types: integers, floats, bool, String
- ✅ Enums (including variants with associated data)
- ✅ Collections: Vec, arrays
- ✅ Option, Result
- ❌ Functions and closures (by design)
- ❌ Trait objects (within plugin structures)

## Safety

Loading dynamic libraries is inherently unsafe. The plugin must:
- Be compiled with a compatible Rust version
- Use the same ABI
- Properly implement the `Checkable` trait
- Export the `create_instance` function with C ABI

## License

MIT OR Apache-2.0

