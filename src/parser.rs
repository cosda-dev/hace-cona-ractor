//! Blueprint Parser — parses AIL artifact files.
//!
//! Extracts YAML schema from AIL (Markdown + YAML) format.

use serde::{Deserialize, Serialize};
use alloc::{string::{String, ToString}, vec::Vec};

/// YAML header extracted from AIL file.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AilHeader {
    pub id: String,
    pub intent: String,
    pub status: String,
    pub locale: String,
}

/// YAML artifact section.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArtifactSection {
    pub name: String,
    pub version: VersionSpec,
    pub classification: ClassificationSpec,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VersionSpec {
    pub major: u32,
    pub minor: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClassificationSpec {
    #[serde(default)]
    pub type_: Vec<String>,
    #[serde(default)]
    pub scale: Vec<String>,
}

/// Identity section.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IdentitySection {
    pub parent: Option<RefSpec>,
    pub owner: Option<RefSpec>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RefSpec {
    #[serde(rename = "type")]
    pub ref_type: String,
    pub value: String,
}

/// Capability section.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CapabilitySection {
    pub name: String,
    pub description: String,
    pub actions: Vec<ActionSpec>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActionSpec {
    #[serde(rename = "action_id")]
    pub id: String,
}

/// Contract section.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContractSection {
    pub input: SchemaSpec,
    pub output: SchemaSpec,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SchemaSpec {
    #[serde(rename = "type")]
    pub schema_type: String,
    pub schema: serde_yaml::Value,
}

/// IO model section.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IoSection {
    pub model: IoModelSpec,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IoModelSpec {
    pub ipo: Option<IpoSpec>,
    pub peg: Option<PegSpec>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IpoSpec {
    pub input: Option<String>,
    pub process: Option<String>,
    pub output: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PegSpec {
    pub port: Option<String>,
    pub execute: Option<String>,
    pub gate: Option<String>,
}

/// Runtime section.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuntimeSection {
    pub target: Vec<String>,
    pub engine: Vec<String>,
}

/// Trait frame generation spec.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TraitFrameSection {
    pub generate: GenerateSpec,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GenerateSpec {
    pub language: Vec<String>,
    pub files: Vec<String>,
}

/// Build section.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuildSection {
    pub output: Vec<String>,
    pub seal: SealSpec,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SealSpec {
    pub required: bool,
}

/// Full parsed AIL YAML.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AilYaml {
    pub header: AilHeader,
    pub artifact: Option<ArtifactSection>,
    pub identity: Option<IdentitySection>,
    pub capability: Option<CapabilitySection>,
    pub contract: Option<ContractSection>,
    pub io: Option<IoSection>,
    pub runtime: Option<RuntimeSection>,
    pub trait_frame: Option<TraitFrameSection>,
    pub artifact_build: Option<BuildSection>,
    pub authority: Option<AuthoritySection>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthoritySection {
    pub ara: AuthoritySpec,
    pub rc: AuthoritySpec,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthoritySpec {
    pub required: Vec<String>,
}

/// Parser for AIL files.
pub struct BlueprintParser;

impl BlueprintParser {
    pub fn new() -> Self {
        Self
    }

    /// Parse an AIL file and extract YAML section.
    pub fn parse_file(&self, path: &std::path::Path) -> Result<AilYaml, ParseError> {
        let content = std::fs::read_to_string(path)
            .map_err(|e| ParseError::Io(e.to_string()))?;
        self.parse_content(&content)
    }

    /// Parse AIL content string.
    pub fn parse_content(&self, content: &str) -> Result<AilYaml, ParseError> {
        // Find YAML section (after --- marker)
        let yaml_content = self.extract_yaml(content)?;
        
        // Parse YAML
        let yaml: AilYaml = serde_yaml::from_str(&yaml_content)
            .map_err(|e| ParseError::YamlParse(e.to_string()))?;
        
        Ok(yaml)
    }

    /// Extract YAML block from AIL (Markdown + YAML).
    fn extract_yaml(&self, content: &str) -> Result<String, ParseError> {
        // AIL format: Markdown narrative, then ---, then YAML
        let parts: Vec<&str> = content.split("---").collect();
        
        if parts.len() < 2 {
            return Err(ParseError::InvalidFormat("Missing YAML section (---)".into()));
        }

        // Get last part (YAML section)
        let yaml_part = parts.last().ok_or_else(|| {
            ParseError::InvalidFormat("Empty YAML section".into())
        })?;

        Ok(yaml_part.trim().to_string())
    }
}

impl Default for BlueprintParser {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ParseError {
    #[error("I/O error: {0}")]
    Io(String),
    
    #[error("YAML parse error: {0}")]
    YamlParse(String),
    
    #[error("Invalid AIL format: {0}")]
    InvalidFormat(String),
}

/// Convert AilYaml to BlueprintIR.
impl From<AilYaml> for crate::ir::BlueprintIR {
    fn from(yaml: AilYaml) -> Self {
        let artifact = yaml.artifact.unwrap_or_default();
        let capability = yaml.capability.unwrap_or_default();
        let contract = yaml.contract.unwrap_or_default();
        let io = yaml.io.unwrap_or_default();
        let runtime = yaml.runtime.unwrap_or_default();
        let trait_frame = yaml.trait_frame.unwrap_or_default();
        let build = yaml.artifact_build.unwrap_or_default();
        let authority = yaml.authority.unwrap_or_default();

        Self {
            id: yaml.header.id.clone(),
            name: artifact.name.clone(),
            version: (artifact.version.major, artifact.version.minor, 0),
            artifact_type: match artifact.classification.type_.first().as_deref() {
                Some(s) if s == "fami" => crate::ir::ArtifactType::Fami,
                Some(s) if s == "nep" => crate::ir::ArtifactType::Nep,
                Some(s) if s == "hyda" => crate::ir::ArtifactType::Hyda,
                Some(s) if s == "reda" => crate::ir::ArtifactType::Reda,
                _ => crate::ir::ArtifactType::Ractor,
            },
            scale: match artifact.classification.scale.first().as_deref() {
                Some(s) if s == "nano" => crate::ir::Scale::Nano,
                Some(s) if s == "micro" => crate::ir::Scale::Micro,
                Some(s) if s == "mini" => crate::ir::Scale::Mini,
                Some(s) if s == "macro" => crate::ir::Scale::Macro,
                _ => crate::ir::Scale::Micro,
            },
            capability: crate::ir::CapabilityIR {
                name: capability.name.clone(),
                description: capability.description.clone(),
                actions: capability.actions.iter().map(|a| a.id.clone()).collect(),
            },
            contract: crate::ir::ContractIR {
                input: crate::ir::SchemaIR {
                    fields: contract.input.schema.as_sequence()
                        .map(|seq| seq.iter().map(|v| crate::ir::FieldIR {
                            name: v["name"].as_str().unwrap_or("").to_string(),
                            field_type: match v["type"].as_str().unwrap_or("string") {
                                "string" => crate::ir::FieldType::String,
                                "number" => crate::ir::FieldType::Number,
                                "boolean" => crate::ir::FieldType::Boolean,
                                "object" => crate::ir::FieldType::Object,
                                "array" => crate::ir::FieldType::Array,
                                "bytes" => crate::ir::FieldType::Bytes,
                                _ => crate::ir::FieldType::String,
                            },
                            required: v["required"].as_bool().unwrap_or(false),
                        }).collect())
                        .unwrap_or_default(),
                },
                output: crate::ir::SchemaIR {
                    fields: contract.output.schema.as_sequence()
                        .map(|seq| seq.iter().map(|v| crate::ir::FieldIR {
                            name: v["name"].as_str().unwrap_or("").to_string(),
                            field_type: match v["type"].as_str().unwrap_or("string") {
                                "string" => crate::ir::FieldType::String,
                                "number" => crate::ir::FieldType::Number,
                                "boolean" => crate::ir::FieldType::Boolean,
                                "object" => crate::ir::FieldType::Object,
                                "array" => crate::ir::FieldType::Array,
                                "bytes" => crate::ir::FieldType::Bytes,
                                _ => crate::ir::FieldType::String,
                            },
                            required: v["required"].as_bool().unwrap_or(false),
                        }).collect())
                        .unwrap_or_default(),
                },
            },
            io: crate::ir::IoIR {
                model: match io.model.ipo.as_ref() {
                    Some(_) => crate::ir::IoModel::IPO,
                    None => match io.model.peg.as_ref() {
                        Some(_) => crate::ir::IoModel::PEG,
                        None => crate::ir::IoModel::RAC,
                    },
                },
                ipo: io.model.ipo.map(|ipo| crate::ir::IpoIR {
                    input: ipo.input.unwrap_or_default(),
                    process: ipo.process.unwrap_or_default(),
                    output: ipo.output.unwrap_or_default(),
                }),
                peg: io.model.peg.map(|peg| crate::ir::PegIR {
                    port: peg.port.unwrap_or_default(),
                    execute: peg.execute.unwrap_or_default(),
                    gate: peg.gate.unwrap_or_default(),
                }),
            },
            runtime: crate::ir::RuntimeIR {
                targets: runtime.target.into_iter().map(|t| match t.as_str() {
                    "wasm" => crate::ir::RuntimeTarget::Wasm,
                    "native" => crate::ir::RuntimeTarget::Native,
                    "python" => crate::ir::RuntimeTarget::Python,
                    "ts" => crate::ir::RuntimeTarget::Ts,
                    _ => crate::ir::RuntimeTarget::Wasm,
                }).collect(),
                engines: runtime.engine.into_iter().map(|e| match e.as_str() {
                    "extism" => crate::ir::RuntimeEngine::Extism,
                    "native" => crate::ir::RuntimeEngine::Native,
                    "pypy" => crate::ir::RuntimeEngine::PyPy,
                    "v8" => crate::ir::RuntimeEngine::V8,
                    _ => crate::ir::RuntimeEngine::Extism,
                }).collect(),
            },
            trait_frame: crate::ir::TraitFrameSpec {
                language: trait_frame.generate.language.first().cloned().unwrap_or_else(|| "rust".to_string()),
                files: trait_frame.generate.files,
            },
            build: crate::ir::BuildSpec {
                output_formats: build.output.into_iter().map(|o| match o.as_str() {
                    "wasm" => crate::ir::OutputFormat::Wasm,
                    "exe" => crate::ir::OutputFormat::Exe,
                    "dll" => crate::ir::OutputFormat::Dll,
                    "amo" => crate::ir::OutputFormat::Amo,
                    _ => crate::ir::OutputFormat::Wasm,
                }).collect(),
                seal_required: build.seal.required,
            },
            authority: crate::ir::AuthoritySpec {
                ara_required: authority.ara.required,
                rc_required: authority.rc.required,
            },
        }
    }
}

impl Default for ArtifactSection {
    fn default() -> Self {
        Self {
            name: String::new(),
            version: VersionSpec { major: 0, minor: 1 },
            classification: ClassificationSpec { type_: Vec::new(), scale: Vec::new() },
        }
    }
}

impl Default for CapabilitySection {
    fn default() -> Self {
        Self {
            name: String::new(),
            description: String::new(),
            actions: Vec::new(),
        }
    }
}

impl Default for ContractSection {
    fn default() -> Self {
        Self {
            input: SchemaSpec { schema_type: "object".to_string(), schema: serde_yaml::Value::Null },
            output: SchemaSpec { schema_type: "object".to_string(), schema: serde_yaml::Value::Null },
        }
    }
}

impl Default for IoSection {
    fn default() -> Self {
        Self {
            model: IoModelSpec { ipo: None, peg: None },
        }
    }
}

impl Default for RuntimeSection {
    fn default() -> Self {
        Self {
            target: vec!["wasm".to_string()],
            engine: vec!["extism".to_string()],
        }
    }
}

impl Default for TraitFrameSection {
    fn default() -> Self {
        Self {
            generate: GenerateSpec { language: vec!["rust".to_string()], files: Vec::new() },
        }
    }
}

impl Default for BuildSection {
    fn default() -> Self {
        Self {
            output: vec!["wasm".to_string()],
            seal: SealSpec { required: false },
        }
    }
}

impl Default for AuthoritySection {
    fn default() -> Self {
        Self {
            ara: AuthoritySpec { required: Vec::new() },
            rc: AuthoritySpec { required: Vec::new() },
        }
    }
}
