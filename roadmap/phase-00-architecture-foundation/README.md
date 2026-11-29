# Phase 00 — Architecture & Repository Foundation

**Milestone:** Hexagonal Foundation & Test Governance  
**Status:** `[COMPLETED]`

---

## 1. Objectives & Scope
Establish a strict hexagonal architecture, split workspace governance, deterministic test harness, and automated CI architecture verifier.

---

## 2. Hexagonal Architecture Specification

- **Domain (`kai-domain`)**:
  - Entities: `Container`, `EngineInfo`, `EngineEvent`.
  - Value Objects: `ContainerId` (guaranteed path-safe, non-empty, alphanumeric), `ContainerState`, `PortMapping`, `Protocol`.
  - Domain Events: `DomainEvent::ContainerActionPerformed`, `DomainEvent::ContainerActionFailed`.
  - Invariants: Domain code depends strictly on `std` + `serde` only. No async runtimes, no HTTP libraries, no GPUI.
- **Ports (`kai-domain::ports`)**:
  - Outbound Traits: `ContainerRuntime`, `EngineLauncher`, `EngineEventSource`, `EventPublisher`, `Clock`.
  - Error Types: `RuntimeError` (`Unreachable`, `NotFound`, `Conflict`, `Rejected`, `Engine`).
- **Application (`kai-application`)**:
  - Use Cases: `ListContainers`, `PerformContainerAction`, `WatchContainerChanges`, `EngineStatus`.
  - Read Models: `ActivityFeed`, `ActivityEvent`.
- **Adapters (`kai-adapter-kiri`)**:
  - Custom Unix socket HTTP 1.1 client with chunked streaming decoder.
  - Kiri REST client implementing `ContainerRuntime` and `EngineEventSource`.
- **Testkit (`kai-testkit`)**:
  - Deterministic fakes: `FakeRuntime`, `FakeLauncher`, `FakeEvents`, `FixedClock`.
  - Automated manifest dependency linter in `tests/architecture.rs`.

---

## 3. Granular Tasks & Subtasks Checklist

- [x] **3.1 Workspace Setup**
  - [x] Configure root Cargo workspace (`/Cargo.toml`) for headless core crates.
  - [x] Configure desktop Cargo workspace (`/desktop/Cargo.toml`) for GPUI crates.
  - [x] Isolate GPUI dependencies to prevent polluting daemon builds.
- [x] **3.2 Domain Layer (`kai-domain`)**
  - [x] Create pure crate with zero external dependencies (std + serde only).
  - [x] Implement validated `ContainerId` value object preventing path traversal.
  - [x] Define container lifecycle state machine (`Running`, `Exited`, `Paused`, `Dead`).
  - [x] Define domain ports in `ports.rs`.
- [x] **3.3 Application Layer (`kai-application`)**
  - [x] Implement `ContainerService` with state validation before action execution.
  - [x] Implement `EngineService` with startup probing.
  - [x] Implement in-memory bounded `ActivityFeed`.
- [x] **3.4 Kiri Adapter Layer (`kai-adapter-kiri`)**
  - [x] Implement zero-dependency Unix domain socket HTTP client.
  - [x] Implement container lifecycle commands (start, stop, restart, pause, unpause, remove).
  - [x] Implement streaming engine event parser over raw socket.
- [x] **3.5 Test Harness & CI Verification**
  - [x] Build `kai-testkit` with mock engine and scripted event streams.
  - [x] Build manifest parser verifying hexagonal boundary rules in `tests/architecture.rs`.
  - [x] Verify zero cyclic dependencies and no UI-to-adapter leaks.

---

## 4. AI Guidance & Implementation Prompt

```markdown
### Goal: Phase 0 Hexagonal Foundation Verification
1. Verify `kai-domain` depends only on `std` and `serde`.
2. Ensure `kai-application` depends only on `kai-domain`.
3. Verify `kai-adapter-kiri` implements domain traits (`ContainerRuntime`, `EngineEventSource`).
4. Run verification:
   cargo test -p kai-testkit --test architecture
   cargo test -p kai-domain -p kai-application -p kai-testkit
```

---

## 5. Verification Commands
```bash
cargo test -p kai-testkit --test architecture
cargo test -p kai-domain -p kai-application -p kai-testkit
```
