# Phase 15 — Application Preferences & System Diagnostics

**Milestone:** Centralized Preferences, Theme Controls, Engine Sockets & Diagnostics  
**Status:** `[LIVE FOUNDATION IMPLEMENTED · ADVANCED EXTENSIONS PLANNED]`

---

## 1. Deep Research: Developer Preferences & Pain Points Solved by Kai

From community feedback across Docker Desktop, OrbStack, and VS Code:

### Pain Point 1: Inflexible Theme & Accessibility Support
- **The Issue**: Developers working in different lighting conditions or using customized desktop themes find apps that force a single mode or require full app restarts to change themes frustrating.
- **How Kai & Kiri Resolve This**:
  - Live, reactive theme switching: Users can switch between **System Auto** (following macOS window appearance in real-time), **Dark Mode** (deep charcoal navy `0x0f1117` with purple accent `0x8b5cf6`), and **Light Mode** (clean white `0xffffff` with purple accent `0x7c3aed`).
  - Theme changes apply immediately to the entire GPUI window tree without restarting the application or dropping state.

### Pain Point 2: Hardcoded Docker Sockets & Multi-Engine Chaos
- **The Issue**: Developers frequently switch between Docker Desktop (`/var/run/docker.sock`), Colima, Podman, and native Kiri (`~/.kiri/run/docker.sock`). Most tools hardcode the socket path or require complex terminal environment variable exports (`DOCKER_HOST`).
- **How Kai & Kiri Resolve This**:
  - Transparent socket discovery and inspection: Kai displays the active socket path in Settings and allows specifying `--socket PATH` or configuring custom daemon socket endpoints with live connection verification.

### Pain Point 3: Missing Keyboard Shortcut Visibility
- **The Issue**: Modern native tools like Zed and Raycast thrive on keyboard shortcuts (`⌘,`, `⌘1`, `⌘2`, `⌘K`, `⌘R`), but developers often struggle to discover them without digging through documentation.
- **How Kai & Kiri Resolve This**:
  - Dedicated **Keyboard Shortcuts Cheat Sheet** integrated into the Settings view displaying all keybindings with their active functions.

### Pain Point 4: Opaque Diagnostics & Bug Report Frustration
- **The Issue**: When container engines fail to start on macOS, users are left with vague error dialogs and don't know where logs are stored to open a GitHub issue.
- **How Kai & Kiri Resolve This**:
  - Settings clearly lists paths to `~/Library/Logs/Kai/kai.log` and `~/.kiri/daemon.log` with one-click path copying and diagnostics bundling.

---

## 2. Hexagonal Architecture Specification

- **Domain (`kai-domain::settings`)**:
  - `UserSettings`: Aggregate with `theme_preference` (`system`, `dark`, `light`), `auto_start_engine: bool`, `confirm_destructive_actions: bool`, `poll_interval_secs: u64`, `custom_socket_path: Option<String>`.
- **Application (`kai-application::settings`)**:
  - `SettingsService`: Manages preference reads, updates, and reactive event notifications.
- **Presentation (`kai-ui`)**:
  - `Section::Settings`: Promoted to a live primary view reachable via sidebar, Command Palette (`⌘K`), or shortcut `⌘,`.
  - `settings_view.rs`:
    - **Appearance & Theme Card**: Interactive theme cards (System, Dark, Light) with "Active" badge and instant switching.
    - **Container Engine & Runtime Card**: Active daemon socket path, supervisor status, and API protocol version.
    - **Keyboard Shortcuts Cheat Sheet**: Interactive table of shortcuts (`⌘,`, `⌘1`, `⌘2`, `⌘K`, `⌘R`, `⌘⇧A`, `Esc`, `Enter`).
    - **System Diagnostics & File Locations**: Direct file paths to application and daemon logs.

---

## 3. Granular Tasks & Subtasks Checklist

- [x] **3.1 Settings Domain Modeling (`kai-domain::settings`)**
  - [x] Define `UserSettings` struct with sensible defaults (`system` theme, auto-start enabled, 5s polling).
  - [x] Re-export `UserSettings` from `kai-domain`.
- [x] **3.2 Settings Application Service (`kai-application::settings`)**
  - [x] Implement thread-safe `SettingsService` with `get`, `update_theme`, `update_auto_start`.
  - [x] Unit test verifying preference mutations.
- [x] **3.3 GPUI Settings Presentation (`kai-ui::settings_view`)**
  - [x] Add `Section::Settings` to `model.rs` and promote sidebar entry to `NavItem::Live(Section::Settings)`.
  - [x] Bind universal macOS preferences shortcut: `⌘ ,` (`secondary-,`) and `⌘ 3`.
  - [x] Build interactive Theme selection buttons (System, Dark, Light) with real-time window repaint.
  - [x] Build Container Engine connection card showing active socket path.
  - [x] Build Keyboard Shortcuts Reference cheat sheet.
  - [x] Build Diagnostics card listing log file paths.
- [x] **3.4 Navigation & Command Palette Integration**
  - [x] Add `nav:settings` to Command Palette (`⌘K`) indexing.
  - [x] Handle selecting "Settings" in Command Palette to switch directly to `Section::Settings`.
- [x] **3.5 Automated Test Verification**
  - [x] Unit test verifying `Section::Settings` is live in `model.rs`.
  - [x] Headless GPUI test verifying `simulate_keystrokes("secondary-,")` navigates to Settings.
  - [x] Headless test verifying `settings_view` renders without panicking.
- [ ] **3.6 Advanced Settings (Future Milestone)**
  - [ ] Atomic JSON persistence to `~/Library/Application Support/Kai/settings.json`.
  - [ ] One-click "Export Diagnostics Zip" bundling sanitized logs to the user's Desktop.
  - [ ] Resource allocation sliders (vCPU cores and RAM limits for Kiri microVM).

---

## 4. AI Guidance & Implementation Prompt

```markdown
### Goal: Verify Live Settings & Preferences (Phase 15 Foundation)
1. Verify `Section::Settings` is a live section in `model.rs`.
2. Verify `⌘,` is bound to `ShowSettings` in `shell.rs`.
3. In `settings_view.rs`, ensure clicking System, Dark, or Light updates `s.theme` and repaints.
4. Run verification:
   cargo test -p kai-domain --lib settings
   cargo test -p kai-application --lib settings
   cargo test --manifest-path desktop/Cargo.toml --test shell
```

---

## 5. Verification Commands
```bash
cargo test -p kai-domain --lib settings
cargo test -p kai-application --lib settings
cargo test --manifest-path desktop/Cargo.toml --test shell
```
