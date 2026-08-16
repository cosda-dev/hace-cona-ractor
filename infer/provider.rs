//! Ractor InferProvider — inference hooks for Ractor module
//!
//! Ractor has code structure inference capability.

use hace_cona_cli::core::infer::{
    InferHook, InferContext, InferResult, InferLevel,
    Plan, PlanStep, ProposalConfidence,
};

/// Ractor Intent Classifier
pub struct RactorIntentInfer;

impl InferHook for RactorIntentInfer {
    fn name(&self) -> &'static str {
        "ractor.intent.classifier"
    }

    fn module(&self) -> &'static str {
        "ractor"
    }

    fn level(&self) -> InferLevel {
        InferLevel::Suggest
    }

    fn can_handle(&self, intent: &str) -> bool {
        intent.contains("ractor") || intent.contains("template") || intent.contains("blueprint")
    }

    fn infer(&self, ctx: &InferContext) -> InferResult {
        let intent_lower = ctx.intent.to_lowercase();

        if intent_lower.contains("create") {
            let plan = Plan::new("ractor.create")
                .with_step(PlanStep::new("init", "ractor:create")
                    .with_arg("name", &ctx.metadata.get("name").cloned().unwrap_or_default())
                    .with_outcome("Ractor template created"))
                .with_duration(1000)
                .with_capability("ractor:create");

            InferResult::with_plan(plan, ProposalConfidence::High, "Create Ractor template")
        } else if intent_lower.contains("parse") {
            let plan = Plan::new("ractor.parse")
                .with_step(PlanStep::new("analyze", "ractor:parse")
                    .with_arg("path", ctx.working_dir.to_str().unwrap_or("."))
                    .with_outcome("Template parsed"))
                .with_duration(2000)
                .with_capability("ractor:parse");

            InferResult::with_plan(plan, ProposalConfidence::High, "Parse Ractor template")
        } else {
            InferResult::no_proposal("Unknown Ractor intent")
        }
    }
}

/// Ractor Structure Infer — suggests code structure
pub struct RactorStructureInfer;

impl InferHook for RactorStructureInfer {
    fn name(&self) -> &'static str {
        "ractor.structure.infer"
    }

    fn module(&self) -> &'static str {
        "ractor"
    }

    fn level(&self) -> InferLevel {
        InferLevel::Generate
    }

    fn infer(&self, ctx: &InferContext) -> InferResult {
        // Suggest AIL-based template structure
        let plan = Plan::new("ractor.structure.suggestion")
            .with_step(PlanStep::new("create_manifest", "fs:create")
                .with_arg("path", "manifest.ail")
                .with_arg("content", "# Ractor Manifest\nname: my-template")
                .with_outcome("Manifest created"))
            .with_step(PlanStep::new("create_schema", "fs:create")
                .with_arg("path", "schema.ail")
                .with_arg("content", "# Schema definition")
                .with_outcome("Schema created"))
            .with_duration(500)
            .with_capability("fs:create");

        InferResult::with_plan(plan, ProposalConfidence::Medium,
            "Suggest AIL-based template structure")
    }
}