//! Ractor Service Provider
//!
//! Registers Ractor module resources with the RegistryContainer.

use hace_cona_cli::core::registry::{RegistryContainer, ResourceType};
use hace_cona_cli::core::provider::ModuleProvider;
use hace_cona_cli::core::context::RuntimeContext;
use std::path::PathBuf;

/// Ractor Service Provider — Generator & Template Engine
pub struct RactorProvider;

impl RactorProvider {
    pub fn new() -> Self {
        Self
    }
}

impl Default for RactorProvider {
    fn default() -> Self {
        Self::new()
    }
}

impl ModuleProvider for RactorProvider {
    fn name(&self) -> &'static str {
        "ractor"
    }

    fn version(&self) -> &'static str {
        "1.0.0"
    }

    fn boot_priority(&self) -> u32 {
        45 // Before HYDA
    }

    fn register(&self, container: &mut RegistryContainer) {
        // Register Ractor commands
        container.commands.register(
            "ractor:create",
            "Create a new Ractor generator",
            PathBuf::from("ractor/commands/create.rs"),
            "ractor",
        );
        container.commands.register(
            "ractor:parse",
            "Parse Ractor template",
            PathBuf::from("ractor/commands/parse.rs"),
            "ractor",
        );
        container.commands.register(
            "ractor:build",
            "Build Ractor template",
            PathBuf::from("ractor/commands/build.rs"),
            "ractor",
        );

        // Register Ractor config
        container.config.register(
            "ractor:runtime",
            toml::toml! {
                template_path = "ractor/templates"
                output_path = "ractor/output"
            },
            PathBuf::from("ractor/registry/config/runtime.toml"),
            "ractor",
        );

        // Register Ractor resources
        container.resources.register(
            "ractor:template:generator",
            ResourceType::Template,
            PathBuf::from("ractor/registry/resource/templates/generator.ail"),
            "ractor",
        );
    }

    fn boot(&self, ctx: &RuntimeContext) {
        log::info!("Ractor provider booted");
    }
}