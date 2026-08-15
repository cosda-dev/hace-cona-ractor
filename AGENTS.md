# HACE SDK — Ractor Primitives Agents Guide

> For Cogninfer working on `sdk/ractor`.

## Primitives

### Atum (Local Actor)
- `LocalActorRuntime`: spawn_actor, bind_memory, schedule, hook
- `AtumWrapper` — shared memory, mailbox, deterministic exec, hookpoints

### Khonsu (Lifecycle)
- `Lifecycle`: create, suspend, resume, migrate
- `KhonsuWrapper` — actor lifecycle & migration

### Salvo (Boundary Gateway)
- `BoundaryGateway`: accept, translate_identity, apply_filter, forward
- `ExternalPacket{source,payload}`, `SalvoWrapper`
- QUIC/WebSocket/TLS, identity mapping

### Zenith (Consensus)
- `ConsensusPrimitive`: propose, vote, commit, generate_proof
- `ZenithWrapper` — state sync, agreement, proof (DEADBEEF stub)

## Missing for Crystallization
1. `Cargo.toml` with deps (serde, thiserror, tokio)
2. Add to `sdk/Cargo.toml` workspace
3. `tests/rota_ractor.rs`
4. Implement `QuicTransport` (not stub)
5. Add `ASI` seal after tests pass

## Invariants
- RactorPrimitive trait: init/execute/snapshot/shutdown
- 4 primitives: Atum, Khonsu, Salvo, Zenith
- Transport: QUIC (stub needs implementation)