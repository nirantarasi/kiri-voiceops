# Phase 15 — Application Preferences & System Diagnostics

**Milestone:** Centralized Preferences, Resource Policies & Diagnostics Bundle  
**Status:** `[PLANNED]`

---

## 1. Objectives & Scope
Provide a centralized system settings hub: appearance preferences, container engine connection settings, resource allocation policies, default AI models, terminal font and shell preferences, update channels, diagnostic bundle export (`kai.log`), and configuration reset.

---

## 2. Hexagonal Architecture Specification

- **Domain (`kai-domain`)**:
  - `UserSettings`: Aggregate with `theme: ThemePreference`, `engine_socket: Option<String>`, `auto_start_bundled: bool`, `terminal: TerminalSettings`, `ai_defaults: AiDefaults`.
  - `DiagnosticReport`: Value object summarizing engine connectivity, system hardware, memory usage, and recent log traces.
- **Ports (`kai-domain::ports`)**:
  - `SettingsStorePort`:
    - `load_settings(&self) -> Result<UserSettings, RuntimeError>`
    - `save_settings(&self, settings: &UserSettings) -> Result<(), RuntimeError>`
    - `reset_settings(&self) -> Result<UserSettings, RuntimeError>`
  - `DiagnosticCollectorPort`:
    - `generate_bundle(&self) -> Result<PathBuf, RuntimeError>`
- **Application (`kai-application`)**:
  - `SettingsService`: Manages user preferences persistence, triggers reactive UI theme changes, and generates sanitized diagnostic zip bundles.
- **Adapters (`kai-adapter-sqlite`, local file store)**:
  - Settings file adapter managing `~/Library/Application Support/Kai/settings.json`.
  - Sanitized log bundler.
- **Presentation (`kai-ui`)**:
  - `SettingsView`: Vertical tabbed navigation:
    - **General**: Theme selection (System/Dark/Light), startup behavior.
    - **Engine**: Socket path selector, bundled Kiri daemon auto-start toggle.
    - **Resources**: CPU and memory allocation limits.
    - **AI & MCP**: Default LLM provider and system instructions.
    - **Terminal**: Font family, font size, default shell executable.
    - **Diagnostics**: Live log tail viewer and "Export Diagnostics Bundle" button.

---

## 3. Granular Tasks & Subtasks Checklist

- [ ] **3.1 Settings Domain Modeling (`kai-domain::settings`)**
  - [ ] Define `UserSettings` aggregate with default values.
  - [ ] Define `SettingsStorePort` and `DiagnosticCollectorPort` in `kai-domain::ports`.
- [ ] **3.2 Settings Persistence Adapter**
  - [ ] Implement atomic file writer for `~/Library/Application Support/Kai/settings.json`.
  - [ ] Implement schema migration for backwards-compatible configuration changes.
- [ ] **3.3 Diagnostics Collector Adapter**
  - [ ] Collect sanitized `kai.log`, `daemon.log`, system architecture, and Kiri engine status.
  - [ ] Package into a `.zip` archive on the user's Desktop for issue reporting.
- [ ] **3.4 Application Layer (`kai-application::settings`)**
  - [ ] Implement `SettingsService` broadcasting configuration changes to active views.
- [ ] **3.5 GPUI Presentation Layer (`kai-ui::settings`)**
  - [ ] Promote `Settings` sidebar item in `model.rs` from `Planned` to `Live`.
  - [ ] Build tabbed `SettingsView` (General, Engine, Resources, AI, Terminal, Diagnostics).
  - [ ] Wire theme radio selection to immediately trigger GPUI window repaints.
  - [ ] Build "Export Diagnostics" button with progress indicator.
- [ ] **3.6 Testkit & Verification**
  - [ ] Unit tests for fallback defaults when settings file is missing or corrupted.

---

## 4. AI Guidance & Implementation Prompt

```markdown
### Goal: Implement Phase 15 Settings and Diagnostics
1. Domain:
   - In `crates/kai-domain/src/settings.rs`, define `UserSettings` and `SettingsStorePort`.
2. Application:
   - In `crates/kai-application/src/settings.rs`, implement `SettingsService`.
3. UI:
   - In `desktop/crates/kai-ui/src/settings_view.rs`, build tabbed settings view.
4. Verification:
   cargo test -p kai-application --lib settings
   cargo test --manifest-path desktop/Cargo.toml
```

---

## 5. Verification Commands
```bash
cargo test -p kai-domain --lib settings
cargo test -p kai-application --lib settings
cargo test -p kai-testkit --test architecture
```
