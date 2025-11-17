//! Example plugin demonstrating structure definition with basic types and enums

use btccl::Checkable;

/// Example enum showing different states
#[derive(Debug, Clone, PartialEq)]
pub enum Status {
    Active,
    Inactive,
    Pending,
}

/// Example enum with associated data
#[derive(Debug, Clone)]
pub enum Priority {
    Low,
    Medium,
    High,
    Critical { escalated: bool },
}

/// User-defined structure with basic types and enums
pub struct UserData {
    // Basic types
    pub id: u64,
    pub name: String,
    pub value: i32,
    pub score: f64,
    pub enabled: bool,
    
    // Enums
    pub status: Status,
    pub priority: Priority,
    
    // Collections of basic types
    pub tags: Vec<String>,
    pub counts: Vec<i32>,
}

impl Checkable for UserData {
    fn validate(&self) -> Result<(), String> {
        let mut errors = Vec::new();
        
        // Check ID is non-zero
        if self.id == 0 {
            errors.push("ID cannot be zero".to_string());
        }
        
        // Check name is not empty
        if self.name.is_empty() {
            errors.push("Name cannot be empty".to_string());
        }
        
        // Check value is within range
        if self.value < 0 || self.value > 1000 {
            errors.push(format!("Value {} must be between 0 and 1000", self.value));
        }
        
        // Check score is valid
        if self.score < 0.0 || self.score > 100.0 {
            errors.push(format!("Score {} must be between 0.0 and 100.0", self.score));
        }
        
        // Status-specific checks
        if self.status == Status::Active && !self.enabled {
            errors.push("Active items must be enabled".to_string());
        }
        
        // Priority-specific checks
        match &self.priority {
            Priority::Critical { escalated } => {
                if !escalated && self.score < 90.0 {
                    errors.push("Non-escalated critical items must have score >= 90".to_string());
                }
            }
            _ => {}
        }
        
        // Check tags
        if self.tags.is_empty() {
            errors.push("At least one tag is required".to_string());
        }
        
        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors.join("; "))
        }
    }
    
    fn type_name(&self) -> &'static str {
        "UserData"
    }
    
    fn debug_info(&self) -> String {
        format!(
            "UserData {{ id: {}, name: \"{}\", value: {}, score: {:.2}, enabled: {}, status: {:?}, priority: {:?}, tags: {} }}",
            self.id, self.name, self.value, self.score, self.enabled, self.status, self.priority, self.tags.len()
        )
    }
}

/// This is the function that gets called by the plugin loader
/// It must be exported with C ABI and named "create_instance"
#[no_mangle]
pub extern "C" fn create_instance() -> Box<dyn Checkable> {
    Box::new(UserData {
        id: 42,
        name: "Test User".to_string(),
        value: 100,
        score: 95.5,
        enabled: true,
        status: Status::Active,
        priority: Priority::Critical { escalated: true },
        tags: vec!["rust".to_string(), "plugin".to_string()],
        counts: vec![1, 2, 3, 4, 5],
    })
}

/// Example: A valid instance
#[no_mangle]
pub extern "C" fn create_valid_instance() -> Box<dyn Checkable> {
    Box::new(UserData {
        id: 1,
        name: "Valid User".to_string(),
        value: 500,
        score: 85.0,
        enabled: true,
        status: Status::Active,
        priority: Priority::High,
        tags: vec!["valid".to_string()],
        counts: vec![10, 20, 30],
    })
}

/// Example: An invalid instance (will fail validation)
#[no_mangle]
pub extern "C" fn create_invalid_instance() -> Box<dyn Checkable> {
    Box::new(UserData {
        id: 0,  // Invalid!
        name: "".to_string(),  // Invalid!
        value: 1500,  // Invalid!
        score: 150.0,  // Invalid!
        enabled: false,
        status: Status::Active,  // Invalid with enabled=false!
        priority: Priority::Critical { escalated: false },
        tags: vec![],  // Invalid!
        counts: vec![],
    })
}

