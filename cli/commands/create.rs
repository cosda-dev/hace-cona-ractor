//! Ractor Commands — create, parse, build

use std::path::PathBuf;
use hace_cona_cli::core::{CliContext, CliResult};
use hace_cona_cli::orch::Command;

/// Create Ractor blueprint
pub struct RactorCreateCommand {
    pub name: String,
    pub output: PathBuf,
}

impl RactorCreateCommand {
    pub fn new(name: String, output: PathBuf) -> Self {
        Self { name, output }
    }
}

impl Command for RactorCreateCommand {
    fn name(&self) -> &'static str {
        "create"
    }

    fn description(&self) -> &'static str {
        "Create a new Ractor blueprint"
    }

    fn execute(&self, ctx: &CliContext, _args: &[String]) -> CliResult {
        let ractor_dir = self.output.join(format!("{}.ractor", self.name));
        std::fs::create_dir_all(&ractor_dir).map_err(|e| e.to_string())?;

        let blueprint = format!(r#"header:
  id: RACTOR://{}.v1
  intent: BLUEPRINT_TO_TRAIT_FRAME
  status: DRAFT
  locale: vi-85

blueprint:
  name: "{}"
  version: "0.1.0"

phase1:
  parse_target: manifest.ail
  output: trait_frame.rs

phase2:
  fill_target: trait_frame.rs
  output: artifact.wasm
"#,
            self.name, self.name
        );
        std::fs::write(ractor_dir.join("blueprint.ail"), blueprint).map_err(|e| e.to_string())?;

        println!("ractor created: {}", ractor_dir.display());
        Ok(())
    }
}

/// Parse AIL to IR
pub struct RactorParseCommand {
    pub path: PathBuf,
}

impl RactorParseCommand {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }
}

impl Command for RactorParseCommand {
    fn name(&self) -> &'static str {
        "parse"
    }

    fn description(&self) -> &'static str {
        "Parse AIL to IR"
    }

    fn execute(&self, ctx: &CliContext, _args: &[String]) -> CliResult {
        println!("parsing: {}", self.path.display());
        Ok(())
    }
}

/// Build Ractor blueprint
pub struct RactorBuildCommand {
    pub path: PathBuf,
}

impl RactorBuildCommand {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }
}

impl Command for RactorBuildCommand {
    fn name(&self) -> &'static str {
        "build"
    }

    fn description(&self) -> &'static str {
        "Build Ractor blueprint to trait frame"
    }

    fn execute(&self, ctx: &CliContext, _args: &[String]) -> CliResult {
        println!("building ractor: {}", self.path.display());
        Ok(())
    }
}