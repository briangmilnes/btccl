pub mod loader;

/// Core trait that all dynamically loaded structures must implement
pub trait Checkable: Send + Sync {
    /// Primary validation function - runs user-defined checks
    fn validate(&self) -> Result<(), String>;
    
    /// Returns the type name of this structure
    fn type_name(&self) -> &'static str;
    
    /// Optional: Returns a debug representation
    fn debug_info(&self) -> String {
        format!("{} instance", self.type_name())
    }
}

/// Result type for validation operations
pub type ValidationResult = Result<(), Vec<String>>;

/// Trait for running additional checks from the host program
pub trait HostChecker {
    /// Run host-side validation on a Checkable instance
    fn check(&self, checkable: &dyn Checkable) -> ValidationResult;
}

/// Function signature that plugins must export to create instances
pub type PluginConstructor = unsafe fn() -> Box<dyn Checkable>;

#[cfg(test)]
mod tests {
    use super::*;

    struct TestStruct {
        value: i32,
    }

    impl Checkable for TestStruct {
        fn validate(&self) -> Result<(), String> {
            if self.value > 0 {
                Ok(())
            } else {
                Err("value must be positive".to_string())
            }
        }

        fn type_name(&self) -> &'static str {
            "TestStruct"
        }
    }

    #[test]
    fn test_validation_success() {
        let test = TestStruct { value: 42 };
        assert!(test.validate().is_ok());
    }

    #[test]
    fn test_validation_failure() {
        let test = TestStruct { value: -1 };
        assert!(test.validate().is_err());
    }
}
