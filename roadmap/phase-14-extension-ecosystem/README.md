# Phase 14 — Extension Ecosystem & Plugin Runtime

**Milestone:** Isolated Plugin Architecture, Wasm/IPC Runtimes & Marketplace Foundation  
**Status:** `[PLANNED]`

---

## 1. Objectives & Scope
Provide a secure, isolated extension system enabling third-party developers to extend Kai without modifying core codebase. Support plugin discovery, installation, configuration, and sandboxed execution for custom AI model providers, MCP tools, monitoring integrations, and themes.

---

## 2. Hexagonal Architecture Specification

- **Domain (`kai-domain`)**:
  - `Extension`: Entity with `id: ExtensionId`, `name: String`, `version: String`, `author: String`, `manifest: ExtensionManifest`, `status: ExtensionStatus` (`Enabled`, `Disabled`, `Error`).
  - `ExtensionCapability`: Enum (`AiProvider`, `McpServer`, `Theme`, `CustomCard`, `Tool`).
  - `ExtensionManifest`: Value object with permissions, entrypoints, and settings schemas.
- **Ports (`kai-domain::ports`)**:
  - `ExtensionRuntimePort`:
    - `load_extension(&self, extension: &Extension) -> Result<PluginHandle, RuntimeError>`
    - `unload_extension(&self, handle: &PluginHandle) -> Result<(), RuntimeError>`
    - `dispatch_call(&self, handle: &PluginHandle, method: &str, params: serde_json::Value) -> Result<serde_json::Value, RuntimeError>`
  - `ExtensionRegistryPort`:
    - `list_installed(&self) -> Result<Vec<Extension>, RuntimeError>`
    - `install_from_path(&self, archive_path: &Path) -> Result<Extension, RuntimeError>`
    - `uninstall(&self, id: &ExtensionId) -> Result<(), RuntimeError>`
- **Application (`kai-application`)**:
  - `ExtensionService`: Manages plugin lifecycle, sandboxing enforcement, permission verification, and event broadcasting.
- **Adapters (`crates/kai-extensions`)**:
  - Out-of-process JSON-RPC or WebAssembly (Wasmtime) runner ensuring an extension crash never crashes the main GPUI process.
- **Presentation (`kai-ui`)**:
  - `ExtensionsView`: Marketplace search, installed extensions list, configuration drawers, toggle switches.

---

## 3. Granular Tasks & Subtasks Checklist

- [ ] **3.1 Extension Domain Modeling (`kai-domain::extension`)**
  - [ ] Define `Extension`, `ExtensionManifest`, `ExtensionCapability`.
  - [ ] Define `ExtensionRuntimePort` and `ExtensionRegistryPort` in `kai-domain::ports`.
- [ ] **3.2 Sandboxed Plugin Runtime (`crates/kai-extensions`)**
  - [ ] Create crate `kai-extensions` implementing `ExtensionRuntimePort`.
  - [ ] Build IPC JSON-RPC or WebAssembly execution harness.
  - [ ] Implement crash isolation (panic catching and automatic plugin restart backoff).
  - [ ] Add architecture test rule in `kai-testkit`.
- [ ] **3.3 Application Layer (`kai-application::extensions`)**
  - [ ] Implement `ExtensionService` managing plugin install directories and setting schemas.
  - [ ] Validate requested permissions against user policy before loading any extension.
- [ ] **3.4 GPUI Presentation Layer (`kai-ui::extensions`)**
  - [ ] Promote `Extensions` sidebar item in `model.rs` from `Planned` to `Live`.
  - [ ] Build `ExtensionsView` with install/uninstall/configure controls.
  - [ ] Build extension settings drawer rendering schema-driven input fields.
- [ ] **3.5 Testkit & Mock Verification**
  - [ ] Implement `FakeExtensionRuntime` in `kai-testkit`.
  - [ ] Unit tests verifying that plugin crashes leave the main application stable.

---

## 4. AI Guidance & Implementation Prompt

```markdown
### Goal: Implement Phase 14 Extension Ecosystem
1. Domain:
   - In `crates/kai-domain/src/extension.rs`, define plugin manifests and runtime ports.
2. Adapter:
   - In `crates/kai-extensions/`, implement isolated execution harness.
3. UI:
   - In `desktop/crates/kai-ui/src/extensions_view.rs`, build plugin manager view.
4. Verification:
   cargo test -p kai-extensions
   cargo test --manifest-path desktop/Cargo.toml
```

---

## 5. Verification Commands
```bash
cargo test -p kai-domain --lib extension
cargo test -p kai-application --lib extensions
cargo test -p kai-testkit --test architecture
```
