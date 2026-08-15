# HACE SDK — Ractor Primitives

> **CONA://ractor.v1** — RAC Plane Primitive Layer

## Concept

Ractor = **FEM specialization / RAC-plane primitive layer** — foundational runtime primitives for the RAC (Remote Actor Communication) plane.

> "The Primitive Layer for RAC Plane Extensions" — provides wrappers for Atum, Salvo, Zenith, Khonsu.

## Primitives

### Atum (Local Actor)
- `LocalActorRuntime` trait: spawn_actor, bind_memory, schedule, hook
- `AtumWrapper` — shared memory, actor mailbox, deterministic execution, hookpoints

### Khonsu (Lifecycle)
- `Lifecycle` trait: create, suspend, resume, migrate
- `KhonsuWrapper` — actor lifecycle and migration

### Salvo (Boundary Gateway)
- `BoundaryGateway` trait: accept, translate_identity, apply_filter, forward
- `ExternalPacket{source,payload}` + `SalvoWrapper`
- QUIC/WebSocket/TLS, identity mapping

### Zenith (Consensus)
- `ConsensusPrimitive` trait: propose, vote, commit, generate_proof
- `ZenithWrapper` — state sync, agreement, proof generation (DEADBEEF stub)

## Transport
- `Transport` trait: send/recv/stream
- `QuicTransport` (stub)

## Core Types
- `RactorPrimitive` trait: init/execute/snapshot/shutdown
- `RuntimeConfig{id,node_id,memory_limit,priority}`
- `RactorContext{session_id,timestamp}`, `RactorMessage{id,payload}`, `RactorResponse{status,data}`, `Snapshot(Vec<u8>)`, `RactorError{InitFailed/ExecutionError/SnapshotError/ShutdownError}`

## Status
- **Source complete** — well-structured primitives
- **Missing `Cargo.toml`** — not buildable standalone
- **Not in workspace** — needs manifest