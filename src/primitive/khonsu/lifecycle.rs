use crate::{RactorPrimitive, RuntimeConfig, RactorContext, RactorMessage, RactorResponse, Snapshot, RactorError};

/// Khonsu: Lifecycle Primitive
/// Responsibilities: Birth, mount, migrate, freeze, destroy.
pub trait Lifecycle {
    fn create(&self, actor_id: &str) -> Result<(), RactorError>;
    fn suspend(&self, actor_id: &str) -> Result<(), RactorError>;
    fn resume(&self, actor_id: &str) -> Result<(), RactorError>;
    fn migrate(&self, actor_id: &str, target_node: &str) -> Result<(), RactorError>;
}

pub struct KhonsuWrapper;

impl RactorPrimitive for KhonsuWrapper {
    fn init(_config: RuntimeConfig) -> Result<(), RactorError> {
        println!("[Khonsu] Initializing Lifecycle Primitive...");
        Ok(())
    }
    fn execute(_ctx: RactorContext, _msg: RactorMessage) -> Result<RactorResponse, RactorError> {
        Ok(RactorResponse { status: "OK".into(), data: vec![] })
    }
    fn snapshot() -> Snapshot { Snapshot(vec![]) }
    fn shutdown() { println!("[Khonsu] Shutting down..."); }
}

impl Lifecycle for KhonsuWrapper {
    fn create(&self, id: &str) -> Result<(), RactorError> {
        println!("[Khonsu] Creating actor {}", id);
        Ok(())
    }
    fn suspend(&self, id: &str) -> Result<(), RactorError> {
        println!("[Khonsu] Suspending actor {}", id);
        Ok(())
    }
    fn resume(&self, id: &str) -> Result<(), RactorError> {
        println!("[Khonsu] Resuming actor {}", id);
        Ok(())
    }
    fn migrate(&self, id: &str, target: &str) -> Result<(), RactorError> {
        println!("[Khonsu] Migrating actor {} to {}", id, target);
        Ok(())
    }
}
