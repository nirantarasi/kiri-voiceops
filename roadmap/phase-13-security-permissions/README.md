# Phase 13 — Platform Security, Credentials & Isolation

**Milestone:** macOS Keychain Secrets, Agent Permission Gates & Audit Logging  
**Status:** `[PLANNED]`

---

## 1. Objectives & Scope
Harden the entire Kai platform: store sensitive API keys in the macOS Keychain, enforce strict sandboxed execution policies for AI agents, implement human-in-the-loop tool authorization gates, redact sensitive data in logs, and maintain a tamper-evident audit log.

---

## 2. Hexagonal Architecture Specification

- **Domain (`kai-domain`)**:
  - `Secret`: Entity with `key: SecretKey`, `label: String`, `scope: SecretScope`.
  - `SecurityPolicy`: Value object defining tool execution rules (`AllowAlways`, `AskEveryTime`, `Deny`).
  - `AuditLogEntry`: Entity with `timestamp: SystemTime`, `actor: String`, `action: String`, `severity: ActionSeverity` (`Info`, `Warning`, `Critical`), `metadata: serde_json::Value`.
- **Ports (`kai-domain::ports`)**:
  - `SecretStorePort`:
    - `set_secret(&self, key: &SecretKey, value: &str) -> Result<(), RuntimeError>`
    - `get_secret(&self, key: &SecretKey) -> Result<Option<String>, RuntimeError>`
    - `delete_secret(&self, key: &SecretKey) -> Result<(), RuntimeError>`
  - `AuditLoggerPort`:
    - `record(&self, entry: AuditLogEntry) -> Result<(), RuntimeError>`
    - `query_audit_logs(&self, limit: usize) -> Result<Vec<AuditLogEntry>, RuntimeError>`
- **Application (`kai-application`)**:
  - `SecurityService`: Manages credential resolution for LLM providers, validates tool call authorization gates, and writes to audit logs.
- **Adapters (`crates/kai-adapter-keychain`, local audit store)**:
  - macOS Keychain Services API adapter using Apple's Security framework.
  - Append-only local structured audit log adapter.
- **Presentation (`kai-ui`)**:
  - `SecurityView`: Credential manager, security audit stream, and tool permission policies.
  - `SecurityConfirmationModal`: High-risk confirmation dialog with explicit parameter inspection.

---

## 3. Granular Tasks & Subtasks Checklist

- [ ] **3.1 Security Domain Modeling (`kai-domain::security`)**
  - [ ] Define `SecretKey`, `SecretScope`, and `SecurityPolicy`.
  - [ ] Define `AuditLogEntry` and `ActionSeverity`.
  - [ ] Define `SecretStorePort` and `AuditLoggerPort` in `kai-domain::ports`.
- [ ] **3.2 macOS Keychain Adapter (`crates/kai-adapter-keychain`)**
  - [ ] Create crate `kai-adapter-keychain` interfacing with Apple Security.framework.
  - [ ] Securely store, retrieve, and delete LLM provider API keys and registry credentials.
  - [ ] Add architecture test rule in `kai-testkit` ensuring presentation code cannot access raw Keychain APIs directly.
- [ ] **3.3 Log Masking & Redaction Engine**
  - [ ] Implement automatic pattern scrubber redacting API keys (`sk-ant-*`, `sk-*`, bearer tokens) from logs and UI displays.
- [ ] **3.4 Application Layer (`kai-application::security`)**
  - [ ] Implement `SecurityService` validating tool permissions before any agent invocation.
  - [ ] Implement audit trail recording for all container deletions, volume prunes, and tool executions.
- [ ] **3.5 GPUI Presentation Layer (`kai-ui::security`)**
  - [ ] Promote `Security` sidebar item in `model.rs` from `Planned` to `Live`.
  - [ ] Build `SecurityView` with API key manager (status, provider, "Change Key" modal).
  - [ ] Build Audit Log table with severity badges and timestamp filtering.
  - [ ] Build `SecurityConfirmationModal` for high-risk actions.
- [ ] **3.6 Testkit & Mock Verification**
  - [ ] Implement in-memory `FakeSecretStore` in `kai-testkit`.
  - [ ] Unit tests verifying that plain text secrets are never persisted in unencrypted configuration files.

---

## 4. AI Guidance & Implementation Prompt

```markdown
### Goal: Implement Phase 13 Platform Security and Keychain Integration
1. Domain:
   - In `crates/kai-domain/src/security.rs`, define `SecretStorePort` and `AuditLoggerPort`.
2. Adapter:
   - In `crates/kai-adapter-keychain/`, implement `SecretStorePort` via macOS Security.framework.
3. Application:
   - In `crates/kai-application/src/security.rs`, implement `SecurityService` with credential resolution.
4. UI:
   - In `desktop/crates/kai-ui/src/security_view.rs`, build credential manager and audit log viewer.
5. Verification:
   cargo test -p kai-adapter-keychain
   cargo test --manifest-path desktop/Cargo.toml
```

---

## 5. Verification Commands
```bash
cargo test -p kai-domain --lib security
cargo test -p kai-application --lib security
cargo test -p kai-testkit --test architecture
```
