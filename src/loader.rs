//! Dynamic library loader for Checkable plugins

use crate::{Checkable, PluginConstructor};
use std::path::Path;

/// Loads a plugin from a dynamic library and creates an instance
pub struct PluginLoader {
    _lib: libloading::Library,
    instance: Box<dyn Checkable>,
}

impl PluginLoader {
    /// Load a plugin from a dynamic library path
    /// 
    /// # Safety
    /// This function loads arbitrary code from a dynamic library.
    /// The library must export a function called `create_instance` that
    /// returns a Box<dyn Checkable>.
    pub unsafe fn load<P: AsRef<Path>>(path: P) -> Result<Self, LoadError> {
        let lib = libloading::Library::new(path.as_ref())
            .map_err(|e| LoadError::LibraryLoadFailed(e.to_string()))?;
        
        let constructor: libloading::Symbol<PluginConstructor> = lib
            .get(b"create_instance")
            .map_err(|e| LoadError::SymbolNotFound(e.to_string()))?;
        
        let instance = constructor();
        
        Ok(PluginLoader {
            _lib: lib,
            instance,
        })
    }
    
    /// Get a reference to the loaded instance
    pub fn instance(&self) -> &dyn Checkable {
        self.instance.as_ref()
    }
    
    /// Run validation on the loaded instance
    pub fn validate(&self) -> Result<(), String> {
        self.instance.validate()
    }
}

#[derive(Debug)]
pub enum LoadError {
    LibraryLoadFailed(String),
    SymbolNotFound(String),
}

impl std::fmt::Display for LoadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LoadError::LibraryLoadFailed(e) => write!(f, "Failed to load library: {}", e),
            LoadError::SymbolNotFound(e) => write!(f, "Symbol not found: {}", e),
        }
    }
}

impl std::error::Error for LoadError {}

