use crate::{RactorPrimitive, RuntimeConfig, RactorContext, RactorMessage, RactorResponse, Snapshot, RactorError};

/// Atum: Local Actor Primitive
/// Responsibilities: Shared memory, actor mailbox, deterministic execution, local hookpoints.
pub trait LocalActorRuntime: RactorPrimitive {
    fn spawn_actor(&self, actor_id: &str) -> Result<(), RactorError>;
    fn bind_memory(&self, address: usize, size: usize) -> Result<(), RactorError>;
    fn schedule(&self, actor_id: &str) -> Result<(), RactorError>;
    fn hook(&self, hook_id: &str, callback: fn());
}

pub struct AtumWrapper;

impl RactorPrimitive for AtumWrapper {
    fn init(_config: RuntimeConfig) -> Result<(), RactorError> {
        println!("[Atum] Initializing Local Actor Primitive...");
        Ok(())
    }
    fn execute(_ctx: RactorContext, _msg: RactorMessage) -> Result<RactorResponse, RactorError> {
        Ok(RactorResponse { status: "OK".into(), data: vec![] })
    }
    fn snapshot() -> Snapshot { Snapshot(vec![]) }
    fn shutdown() { println!("[Atum] Shutting down..."); }
}

impl LocalActorRuntime for AtumWrapper {
    fn spawn_actor(&self, id: &str) -> Result<(), RactorError> {
        println!("[Atum] Spawning actor {}", id);
        Ok(())
    }
    fn bind_memory(&self, addr: usize, size: usize) -> Result<(), RactorError> {
        println!("[Atum] Binding memory at {:#x} ({} bytes)", addr, size);
        Ok(())
    }
    fn schedule(&self, id: &str) -> Result<(), RactorError> {
        println!("[Atum] Scheduling actor {}", id);
        Ok(())
    }
    fn hook(&self, id: &str, _cb: fn()) {
        println!("[Atum] Mounting hook {}", id);
    }
}
