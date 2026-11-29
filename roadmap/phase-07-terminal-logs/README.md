# Phase 07 — Developer Tools: Embedded Terminal & Log Explorer

**Milestone:** Native GPU Terminal Emulator (PTY) & High-Throughput Log Streamer  
**Status:** `[PLANNED]`

---

## 1. Objectives & Scope
Integrate a lightning-fast, native GPUI terminal emulator and multi-container log explorer into Kai. Support interactive container exec (`kiri exec -it`), host shell sessions, PTY allocation, split panes, ANSI color parsing, regex log filtering, and log export.

---

## 2. Hexagonal Architecture Specification

- **Domain (`kai-domain`)**:
  - `TerminalSession`: Entity with `id: TerminalId`, `title: String`, `size: PtySize` (rows, cols).
  - `LogEntry`: Entity with `timestamp: SystemTime`, `source: LogSource` (stdout/stderr), `message: String`, `container_id: ContainerId`.
  - `LogFilter`: Value object with `query: Option<String>`, `severity: Option<LogLevel>`, `since: Option<SystemTime>`.
- **Ports (`kai-domain::ports`)**:
  - `PtyProviderPort`:
    - `spawn_host_shell(&self, size: PtySize) -> Result<(TerminalId, PtyWriter, PtyReaderStream), RuntimeError>`
    - `spawn_container_exec(&self, container_id: &ContainerId, cmd: &[String], size: PtySize) -> Result<(TerminalId, PtyWriter, PtyReaderStream), RuntimeError>`
    - `resize_pty(&self, id: &TerminalId, size: PtySize) -> Result<(), RuntimeError>`
  - `LogStreamPort`:
    - `stream_logs(&self, container_id: &ContainerId, filter: LogFilter) -> Result<LogStream, RuntimeError>`
- **Application (`kai-application`)**:
  - `TerminalService`: Manages active PTY session lifecycles, tabbed terminals, and input/output channels.
  - `LogExplorerService`: Buffers streaming log lines and applies in-memory regex filters without UI blocking.
- **Adapters (`kai-adapter-pty`, `kai-adapter-kiri`)**:
  - PTY adapter using Unix `openpty` / `forkpty`.
  - ANSI parser using `vte` crate.
  - Demultiplexed container log streaming adapter.
- **Presentation (`kai-ui`)**:
  - `TerminalView`: Native GPUI monospace text grid with cursor blinking, font selection, and clipboard copy/paste.
  - `LogsView`: Virtualized high-speed log list, search input, auto-scroll toggle, timestamp display, and export button.

---

## 3. Granular Tasks & Subtasks Checklist

- [ ] **3.1 PTY Engine & Terminal Domain (`kai-domain::terminal`)**
  - [ ] Define `PtySize` and `TerminalSession` entities.
  - [ ] Define `PtyProviderPort` in `kai-domain::ports`.
  - [ ] Implement `TerminalService` in `kai-application`.
  - [ ] Implement Unix PTY fork and spawn adapter.
- [ ] **3.2 GPUI Terminal View (`kai-ui::terminal`)**
  - [ ] Integrate `vte` parser to translate ANSI escape sequences into styled text spans.
  - [ ] Implement monospace font atlas drawing in GPUI.
  - [ ] Implement keyboard keystroke forwarding to PTY writer.
  - [ ] Implement terminal resize event handling updating PTY window size.
  - [ ] Add "Open Terminal" button on running container rows.
- [ ] **3.3 Log Explorer & Streamer (`kai-domain::logs`, `kai-ui::logs`)**
  - [ ] Define `LogEntry` and `LogStreamPort`.
  - [ ] Implement chunked stream demuxing (Docker 8-byte header separating stdout vs stderr).
  - [ ] Build virtualized `LogsView` capable of rendering 100,000+ lines at 60 FPS.
  - [ ] Implement search, regex filtering, and timestamp formatting toggles.
  - [ ] Implement "Export Logs" button saving to local file.
- [ ] **3.4 UI Navigation Promotion**
  - [ ] Promote `Terminal` (`⌘5`) and `Logs` (`⌘6`) sidebar items from `Planned` to `Live`.
- [ ] **3.5 Testkit & Mock Verification**
  - [ ] Build `FakePtyProvider` generating scripted shell output in `kai-testkit`.
  - [ ] Headless test verifying ANSI color parsing and log filtering.

---

## 4. AI Guidance & Implementation Prompt

```markdown
### Goal: Implement Phase 7 Terminal and Logs Explorer
1. Domain:
   - In `crates/kai-domain/src/terminal.rs` and `logs.rs`, define entities and ports.
2. Application:
   - In `crates/kai-application/src/`, implement `TerminalService` and `LogExplorerService`.
3. UI:
   - In `desktop/crates/kai-ui/src/terminal.rs`, build GPUI terminal view with `vte` parser.
   - In `desktop/crates/kai-ui/src/logs.rs`, build virtualized log list with search filter.
4. Verification:
   cargo test -p kai-application --lib terminal
   cargo test -p kai-application --lib logs
   cargo test --manifest-path desktop/Cargo.toml
```

---

## 5. Verification Commands
```bash
cargo test -p kai-domain --lib terminal
cargo test -p kai-application --lib terminal
cargo test --manifest-path desktop/Cargo.toml
```
