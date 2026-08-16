//! Trait Frame — generated Rust code for trait, model, and ABI.
//!
//! Output files that Ractor generates from BlueprintIR.

use alloc::{string::{String, ToString}, vec::Vec};

/// Generated trait frame files.
#[derive(Debug, Clone)]
pub struct TraitFrame {
    /// trait.rs — main trait definition.
    pub trait_file: TraitFile,
    /// model.rs — data structures for input/output.
    pub model_file: ModelFile,
    /// abi.rs — ABI bindings.
    pub abi_file: AbiFile,
    /// manifest.rs — artifact manifest.
    pub manifest_file: ManifestFile,
}

#[derive(Debug, Clone)]
pub struct TraitFile {
    pub path: String,
    pub content: String,
}

#[derive(Debug, Clone)]
pub struct ModelFile {
    pub path: String,
    pub content: String,
}

#[derive(Debug, Clone)]
pub struct AbiFile {
    pub path: String,
    pub content: String,
}

#[derive(Debug, Clone)]
pub struct ManifestFile {
    pub path: String,
    pub content: String,
}

impl TraitFrame {
    /// Get all files in the frame.
    pub fn files(&self) -> Vec<(&str, &str)> {
        vec![
            (&self.trait_file.path, &self.trait_file.content),
            (&self.model_file.path, &self.model_file.content),
            (&self.abi_file.path, &self.abi_file.content),
            (&self.manifest_file.path, &self.manifest_file.content),
        ]
    }
}