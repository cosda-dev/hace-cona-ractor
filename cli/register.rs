//! Ractor CLI Registration

use hace_cona_cli::orch::{CliModule, CommandRegistry};
use super::commands::*;

/// Ractor CLI Module — Blueprint to Trait Frame Generator
pub struct RactorCli;

impl CliModule for RactorCli {
    fn register(&self, registry: &mut CommandRegistry) {
        registry.register_ractor(RactorCreateCommand {
            name: "my-ractor".to_string(),
            output: std::path::PathBuf::from("."),
        });
        registry.register_ractor(RactorParseCommand {
            path: std::path::PathBuf::from("."),
        });
        registry.register_ractor(RactorBuildCommand {
            path: std::path::PathBuf::from("."),
        });
    }

    fn name(&self) -> &'static str {
        "ractor"
    }

    fn version(&self) -> &'static str {
        "1.0.0"
    }
}