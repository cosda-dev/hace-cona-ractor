use crate::{RactorPrimitive, RuntimeConfig, RactorContext, RactorMessage, RactorResponse, Snapshot, RactorError};

/// Salvo: Boundary Primitive
/// Responsibilities: QUIC, WebSocket, TLS, identity mapping, boundary gate.
pub trait BoundaryGateway: RactorPrimitive {
    fn accept(&self, packet: ExternalPacket) -> Result<(), RactorError>;
    fn translate_identity(&self, ext_id: &str) -> String;
    fn apply_filter(&self, intent: &str) -> bool;
    fn forward(&self, target: &str, msg: RactorMessage) -> Result<(), RactorError>;
}

pub struct ExternalPacket {
    pub source: String,
    pub payload: Vec<u8>,
}

pub struct SalvoWrapper;

impl RactorPrimitive for SalvoWrapper {
    fn init(_config: RuntimeConfig) -> Result<(), RactorError> {
        println!("[Salvo] Initializing Boundary Primitive...");
        Ok(())
    }
    fn execute(_ctx: RactorContext, _msg: RactorMessage) -> Result<RactorResponse, RactorError> {
        Ok(RactorResponse { status: "OK".into(), data: vec![] })
    }
    fn snapshot() -> Snapshot { Snapshot(vec![]) }
    fn shutdown() { println!("[Salvo] Shutting down..."); }
}

impl BoundaryGateway for SalvoWrapper {
    fn accept(&self, packet: ExternalPacket) -> Result<(), RactorError> {
        println!("[Salvo] Accepting packet from {}", packet.source);
        Ok(())
    }
    fn translate_identity(&self, ext_id: &str) -> String {
        format!("internal://{}", ext_id)
    }
    fn apply_filter(&self, intent: &str) -> bool {
        println!("[Salvo] Filtering intent: {}", intent);
        true
    }
    fn forward(&self, target: &str, _msg: RactorMessage) -> Result<(), RactorError> {
        println!("[Salvo] Forwarding to {}", target);
        Ok(())
    }
}
