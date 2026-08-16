// hace-fem-ractor-sdk: The Primitive Layer for RAC Plane Extensions.
// This SDK provides the foundational wrappers for Atum, Salvo, Zenith, and Khonsu.

pub mod primitive {
    pub mod atum;
    pub mod salvo;
    pub mod zenith;
    pub mod khonsu;
}

pub mod transport {
    pub mod quic;
}

pub mod contract {
    pub mod message;
    pub mod envelope;
    pub mod capability;
}

pub mod adapter {
    pub mod racid;
    pub mod racex;
    pub mod raco;
}

/// The Universal Ractor Primitive Interface
pub trait RactorPrimitive {
    fn init(config: RuntimeConfig) -> Result<(), RactorError> where Self: Sized;
    fn execute(ctx: RactorContext, msg: RactorMessage) -> Result<RactorResponse, RactorError>;
    fn snapshot() -> Snapshot;
    fn shutdown();
}

#[derive(Debug, Clone)]
pub struct RuntimeConfig {
    pub node_id: String,
    pub memory_limit: usize,
    pub priority: u8,
}

#[derive(Debug, Clone)]
pub struct RactorContext {
    pub session_id: String,
    pub timestamp: u64,
}

#[derive(Debug, Clone)]
pub struct RactorMessage {
    pub id: String,
    pub payload: Vec<u8>,
}

#[derive(Debug, Clone)]
pub struct RactorResponse {
    pub status: String,
    pub data: Vec<u8>,
}

#[derive(Debug, Clone)]
pub struct Snapshot(pub Vec<u8>);

#[derive(Debug)]
pub enum RactorError {
    InitFailed(String),
    ExecutionError(String),
    SnapshotError(String),
    ShutdownError(String),
}
