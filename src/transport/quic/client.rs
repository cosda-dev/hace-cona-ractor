/// Transport Primitive: QUIC
/// Pure transport layer, separated from Salvo's security boundary.
pub trait Transport {
    fn send(&self, target: &str, data: Vec<u8>) -> Result<(), TransportError>;
    fn recv(&self) -> Result<Vec<u8>, TransportError>;
    fn stream(&self, target: &str) -> Result<Vec<u8>, TransportError>;
}

#[derive(Debug)]
pub enum TransportError {
    ConnectionFailed(String),
    Timeout,
    StreamBroken,
}

pub struct QuicTransport;

impl Transport for QuicTransport {
    fn send(&self, target: &str, data: Vec<u8>) -> Result<(), TransportError> {
        println!("[QUIC] Sending {} bytes to {}", data.len(), target);
        Ok(())
    }
    fn recv(&self) -> Result<Vec<u8>, TransportError> {
        Ok(vec![])
    }
    fn stream(&self, target: &str) -> Result<Vec<u8>, TransportError> {
        println!("[QUIC] Opening stream to {}", target);
        Ok(vec![])
    }
}
