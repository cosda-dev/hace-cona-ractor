//! Intermediate Representation (IR) — canonical form between YAML and Trait Frame.
//!
//! This is the internal data structure that Ractor works with after parsing
//! the AIL YAML schema.

use alloc::{string::{String, ToString}, vec::Vec};
use serde::{Deserialize, Serialize};

/// Blueprint IR — canonical representation of an artifact blueprint.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlueprintIR {
    /// Artifact identity.
    pub id: String,
    pub name: String,
    pub version: (u32, u32, u32),
    
    /// Classification.
    pub artifact_type: ArtifactType,
    pub scale: Scale,
    
    /// Capability description.
    pub capability: CapabilityIR,
    
    /// Contract (input/output schema).
    pub contract: ContractIR,
    
    /// IO model.
    pub io: IoIR,
    
    /// Runtime target.
    pub runtime: RuntimeIR,
    
    /// Trait frame generation spec.
    pub trait_frame: TraitFrameSpec,
    
    /// Build output spec.
    pub build: BuildSpec,
    
    /// Authority requirements.
    pub authority: AuthoritySpec,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum ArtifactType {
    Ractor,
    Fami,
    Nep,
    Hyda,
    Reda,
}

impl Default for ArtifactType {
    fn default() -> Self {
        Self::Ractor
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum Scale {
    Nano,
    Micro,
    Mini,
    Macro,
}

impl Default for Scale {
    fn default() -> Self {
        Self::Micro
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CapabilityIR {
    pub name: String,
    pub description: String,
    pub actions: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContractIR {
    pub input: SchemaIR,
    pub output: SchemaIR,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SchemaIR {
    pub fields: Vec<FieldIR>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FieldIR {
    pub name: String,
    pub field_type: FieldType,
    pub required: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum FieldType {
    String,
    Number,
    Boolean,
    Object,
    Array,
    Bytes,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IoIR {
    pub model: IoModel,
    pub ipo: Option<IpoIR>,
    pub peg: Option<PegIR>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum IoModel {
    IPO,
    PEG,
    RAC,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IpoIR {
    pub input: String,
    pub process: String,
    pub output: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PegIR {
    pub port: String,
    pub execute: String,
    pub gate: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuntimeIR {
    pub targets: Vec<RuntimeTarget>,
    pub engines: Vec<RuntimeEngine>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum RuntimeTarget {
    Wasm,
    Native,
    Python,
    Ts,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum RuntimeEngine {
    Extism,
    Native,
    PyPy,
    V8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TraitFrameSpec {
    pub language: String,
    pub files: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuildSpec {
    pub output_formats: Vec<OutputFormat>,
    pub seal_required: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum OutputFormat {
    Wasm,
    Exe,
    Dll,
    Amo,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthoritySpec {
    pub ara_required: Vec<String>,
    pub rc_required: Vec<String>,
}

impl Default for AuthoritySpec {
    fn default() -> Self {
        Self {
            ara_required: Vec::new(),
            rc_required: Vec::new(),
        }
    }
}