# Static Linking Example: Fast Incremental Compilation

This example demonstrates the **recommended approach** for most use cases:
- Config defined in separate crate (`config_y`)
- Application depends on config crate (`app_x`)
- Full type safety at compile time
- Fast incremental compilation
- Fail-fast validation at startup

## Architecture

```
┌─────────────────────────────────┐
│  config_y (library)             │
│  ├─ ConfigY struct              │
│  ├─ Validation rules            │
│  ├─ Semantic checks             │
│  └─ Factory function            │
└─────────────────────────────────┘
                │
                │ compile-time dependency
                │ (statically linked)
                ▼
┌─────────────────────────────────┐
│  app_x (binary)                 │
│  ├─ Load config                 │
│  ├─ Run validations             │
│  ├─ Fail fast if invalid        │
│  └─ Run application             │
└─────────────────────────────────┘
```

## Usage

### First Build (both crates compile)

```bash
cd app_x
cargo build
# Compiles: btccl, config_y, app_x
# Time: ~5-10 seconds (first time)

cargo run
```

### Modify Config (only config_y recompiles)

Edit `config_y/src/lib.rs`, change the config values:

```rust
pub fn create_config() -> ConfigY {
    ConfigY {
        max_connections: 500,  // Changed from 100
        timeout_seconds: 60,    // Changed from 30
        allowed_hosts: vec![
            "api.example.com".to_string(),
            "newhost.example.com".to_string(),  // Added
        ],
        enable_tls: true,
    }
}
```

Then rebuild:

```bash
cargo build
# Compiles: ONLY config_y (cached btccl and app_x code)
# Relinks: app_x with new config_y
# Time: ~1-2 seconds (incremental)

cargo run
```

### Change Validation Rules

Edit `config_y/src/lib.rs`, add new validation:

```rust
impl Checkable for ConfigY {
    fn validate(&self) -> Result<(), String> {
        // ... existing checks ...
        
        // Add new check
        if self.max_connections > 500 {
            errors.push("max_connections must be <= 500".to_string());
        }
        
        // ...
    }
}
```

Rebuild - still fast! Only `config_y` recompiles.

### Change Application Logic

Edit `app_x/src/main.rs`:

```bash
cargo build
# Compiles: ONLY app_x (cached btccl and config_y)
# Time: ~1 second
```

## Benefits

### ✅ Type Safety
- Full compile-time type checking
- If ConfigY changes, app_x won't compile until updated
- No unsafe code needed

### ✅ Fast Iteration
- **Incremental compilation**: Only changed crates recompile
- **Fast relinking**: Sub-second in most cases
- **Cached artifacts**: Rust reuses compiled code aggressively

### ✅ Fail Fast
- All validations run at startup
- Application exits immediately if config is invalid
- Clear error messages

### ✅ No Runtime Overhead
- Static linking (no dlopen/LoadLibrary)
- Direct function calls (no vtable for most calls)
- Compiler can inline across crate boundaries

### ✅ Simple
- No FFI, no unsafe, no serialization
- Standard Rust workflow
- Easy to test and debug

## Comparison with Dynamic Loading

| Feature | Static Linking (this) | Dynamic Loading |
|---------|---------------------|-----------------|
| Type safety | ✓ Full | ⚠️ Trait-level only |
| Speed | ✓ Fast incremental | ✓ No recompilation |
| Simplicity | ✓ Standard Rust | ✗ Unsafe FFI |
| Hot reload | ✗ Need restart | ✓ Can swap at runtime |
| ABI stability | ✓ Not needed | ✗ Major concern |
| Use case | Config changes | Plugin system |

## When to Use Each

**Use Static Linking (this approach) when:**
- ✓ Config/settings that change during development
- ✓ You control both the app and config
- ✓ Restart on config change is acceptable
- ✓ You want maximum type safety

**Use Dynamic Loading when:**
- ✓ Third-party plugins (you don't control)
- ✓ Hot reload without restart required
- ✓ Multiple plugin versions need to coexist
- ✓ Plugin discovery at runtime

## Performance Test

To see the speed difference:

```bash
# First build
cd app_x
time cargo build --release
# ~5-10 seconds

# Modify config_y/src/lib.rs (change one value)
time cargo build --release
# ~1-2 seconds (90% faster!)

# Modify app_x/src/main.rs (change application code)
time cargo build --release
# ~1 second (config_y and btccl cached)
```

## Workflow Example

```bash
# Developer workflow
1. Edit config: vim ../config_y/src/lib.rs
2. Test: cargo run  # Fast! Only config recompiles
3. Iterate: repeat steps 1-2
4. Deploy: cargo build --release
```

This is the recommended approach for 90% of use cases!

