//! Configuration Y - User-defined config that can be modified and recompiled quickly

use btccl::Checkable;

/// User's configuration with business rules
#[derive(Debug, Clone)]
pub struct ConfigY {
    pub max_connections: u32,
    pub timeout_seconds: u64,
    pub allowed_hosts: Vec<String>,
    pub enable_tls: bool,
}

impl Checkable for ConfigY {
    fn validate(&self) -> Result<(), String> {
        let mut errors = Vec::new();
        
        // Validation rules defined by user
        if self.max_connections == 0 {
            errors.push("max_connections must be > 0".to_string());
        }
        
        if self.max_connections > 10000 {
            errors.push("max_connections must be <= 10000".to_string());
        }
        
        if self.timeout_seconds == 0 {
            errors.push("timeout_seconds must be > 0".to_string());
        }
        
        if self.timeout_seconds > 3600 {
            errors.push("timeout_seconds must be <= 3600 (1 hour)".to_string());
        }
        
        if self.allowed_hosts.is_empty() {
            errors.push("allowed_hosts cannot be empty".to_string());
        }
        
        // Check for duplicate hosts
        let mut hosts_set = std::collections::HashSet::new();
        for host in &self.allowed_hosts {
            if !hosts_set.insert(host) {
                errors.push(format!("Duplicate host: {}", host));
            }
        }
        
        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors.join("; "))
        }
    }
    
    fn type_name(&self) -> &'static str {
        "ConfigY"
    }
    
    fn debug_info(&self) -> String {
        format!(
            "ConfigY {{ max_connections: {}, timeout: {}s, hosts: {}, tls: {} }}",
            self.max_connections,
            self.timeout_seconds,
            self.allowed_hosts.len(),
            self.enable_tls
        )
    }
}

/// Factory function to create the configuration
/// This is what users modify when they want to change config
pub fn create_config() -> ConfigY {
    ConfigY {
        max_connections: 100,
        timeout_seconds: 30,
        allowed_hosts: vec![
            "api.example.com".to_string(),
            "db.example.com".to_string(),
            "cache.example.com".to_string(),
        ],
        enable_tls: true,
    }
}

/// Additional semantic checks beyond basic validation
pub fn semantic_checks(config: &ConfigY) -> Result<(), Vec<String>> {
    let mut errors = Vec::new();
    
    // Example: Cross-field validation
    if !config.enable_tls && config.allowed_hosts.iter().any(|h| h.contains("api")) {
        errors.push("API hosts require TLS to be enabled".to_string());
    }
    
    // Example: Performance checks
    if config.max_connections > 1000 && config.timeout_seconds < 10 {
        errors.push("High connection count with low timeout may cause issues".to_string());
    }
    
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_valid_config() {
        let config = create_config();
        assert!(config.validate().is_ok());
        assert!(semantic_checks(&config).is_ok());
    }

    #[test]
    fn test_invalid_max_connections() {
        let config = ConfigY {
            max_connections: 0,
            ..create_config()
        };
        assert!(config.validate().is_err());
    }

    #[test]
    fn test_semantic_tls_check() {
        let mut config = create_config();
        config.enable_tls = false;
        // Should fail semantic check because we have api.example.com
        assert!(semantic_checks(&config).is_err());
    }
}

