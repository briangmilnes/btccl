# Type Sharing Across Dynamic Boundaries

## The Problem

When using dynamic loading, we face a fundamental challenge:
- The host program is compiled separately from the plugin
- Rust doesn't guarantee ABI stability
- Trait objects erase concrete types

## Solution Approaches

### Approach 1: Shared Dependency + Serialization

**Structure:**
```
shared_types/     ← Common library
  ├─ Config struct definition
  └─ Serialization traits

host_program/     ← Depends on shared_types
  └─ Links to plugin at runtime

plugin/           ← Depends on shared_types
  └─ Compiled to .so
```

**Implementation:**

```rust
// shared_types/src/lib.rs
use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Config {
    pub id: u64,
    pub name: String,
    pub value: i32,
}

impl Config {
    pub fn validate(&self) -> Result<(), String> {
        if self.id == 0 {
            return Err("ID cannot be zero".to_string());
        }
        Ok(())
    }
}

// Safe FFI boundary: pass as bytes
pub trait ConfigProvider {
    fn get_config_bytes(&self) -> Vec<u8>;
}
```

```rust
// plugin/src/lib.rs
use shared_types::{Config, ConfigProvider};

struct MyPlugin {
    config: Config,
}

impl ConfigProvider for MyPlugin {
    fn get_config_bytes(&self) -> Vec<u8> {
        bincode::serialize(&self.config).unwrap()
    }
}

#[no_mangle]
pub extern "C" fn get_config_bytes(len_out: *mut usize) -> *mut u8 {
    let config = Config { id: 42, name: "test".into(), value: 100 };
    let bytes = bincode::serialize(&config).unwrap();
    let len = bytes.len();
    let ptr = bytes.as_ptr() as *mut u8;
    std::mem::forget(bytes);
    unsafe { *len_out = len };
    ptr
}
```

```rust
// host/src/main.rs
use shared_types::Config;

unsafe {
    let lib = Library::new("plugin.so")?;
    let func: Symbol<unsafe extern "C" fn(*mut usize) -> *mut u8> 
        = lib.get(b"get_config_bytes")?;
    
    let mut len = 0;
    let ptr = func(&mut len);
    let bytes = std::slice::from_raw_parts(ptr, len);
    
    // Now we have type-safe deserialization!
    let config: Config = bincode::deserialize(bytes)?;
    config.validate()?;
    
    // Both host and plugin agree on what Config is
}
```

### Approach 2: Repr(C) Structs (Limited But Fast)

```rust
// shared_types/src/lib.rs
#[repr(C)]
pub struct SimpleConfig {
    pub id: u64,
    pub value: i32,
    pub enabled: bool,
}
```

**Guarantees:**
- ✓ C-compatible layout is stable
- ✓ Fast (no serialization)
- ✗ Limited to POD types (no String, Vec, etc.)
- ✗ Still unsafe across FFI boundary

### Approach 3: Build-Time Code Generation

Use a schema definition that generates code for both sides:

```rust
// config.schema
struct Config {
    id: u64,
    name: String,
    tags: Vec<String>,
}
```

Build script generates:
- Rust struct definition
- Validation code
- Serialization code
- FFI wrappers

This ensures both sides are generated from the same source.

## Recommendation

For your use case (config validation with type safety):

**Use Approach 1: Shared Dependency + Serialization**

1. Create `btccl_types` crate with common structs
2. Both host and plugins depend on it
3. Pass data across FFI as serialized bytes
4. Deserialize on both sides to get type-safe access

This gives you:
- ✓ Type-checked struct definitions
- ✓ Compile-time validation that both sides agree
- ✓ Runtime type safety via serialization
- ✓ Can use arbitrary types (String, Vec, enums, etc.)

The serialization overhead is small compared to the safety gained.

