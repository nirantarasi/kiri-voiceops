# Phase 02 — Overview Dashboard Redesign & Global Navigation

**Milestone:** Single-Pane Workspace Overview & Spotlight Search  
**Status:** `[COMPLETED]`

---

## 1. Objectives & Scope
Redesign the existing Overview dashboard into an information-dense, dark-first developer infrastructure workspace following the Linear / Raycast / Docker Desktop design language. Implement a global command palette (`⌘K`) with sliding-window auto-scrolling across all navigation destinations, containers, and quick actions.

---

## 2. Hexagonal Architecture Specification

- **Domain (`kai-domain`)**:
  - `OverviewSnapshot`: Complete aggregated state of the workspace.
  - `ContainerStatsSummary`: Real container counts (total, running, stopped, paused) and running ratio.
  - `ResourceMetrics`: CPU %, Memory bytes, Disk bytes, and honest module status.
  - `ImageSummary`, `NetworkSummary`, `AiSessionSummary`: Infrastructure and AI preview summaries.
  - `SearchItem`, `SearchCategory` (`Navigation`, `Container`, `Action`, `Setting`).
  - `QuickAction`: Domain value object for high-frequency operations.
- **Application (`kai-application`)**:
  - `OverviewService`: Aggregates real container metrics, engine status, and domain events into `OverviewSnapshot`.
  - `SearchService`: Indexes 16 workspace destinations, active/stopped containers, and quick actions; provides multi-category search.
- **Presentation (`kai-ui` via Rune Framework)**:
  - `overview/` Modules:
    - `engine_card.rs`: Online/Offline pill, engine version, API version, OS/Arch, start engine trigger.
    - `container_card.rs`: Container counts and multi-segment proportional distribution bar with `View All (⌘2)`.
    - `resource_card.rs`: CPU, Memory, Disk stat dials + honest host telemetry inactive explanation.
    - `quick_actions.rs`: Action bar (`Refresh ⌘R`, `Start Engine`, `Toggle Stopped ⌘⇧A`, `Command Palette ⌘K`, `Containers ⌘2`).
    - `running_containers.rs`: Compact running workloads table with inline Stop, Restart, and Edit actions.
    - `recent_activity.rs`: Event icon status feed with relative timestamps (`ago()`).
    - `infra_ai_cards.rs`: Previews for Image Cache (P4), Networks (P5), and AI Workspace (P8).
  - `command_palette.rs`: Centered spotlight modal powered by `rune::Latest` (debounced query cancellation), `rune-edit` text input, sliding window auto-scrolling, `Enter` execution, and `Escape` dismissal.
  - `rune-motion`: 120Hz springs for cards, proportional distribution bars, and modal entrance/exit transitions.

---

## 3. Granular Tasks & Subtasks Checklist

- [x] **3.1 Overview Layout & Vital Cards (Row 1)**
  - [x] Implement `engine_card.rs` with live connection status and start trigger.
  - [x] Implement `container_card.rs` with proportional multi-segment distribution progress bar.
  - [x] Implement `resource_card.rs` with dials and honest fallback (no fake percentages).
- [x] **3.2 Quick Actions Bar (Row 2)**
  - [x] Build horizontal action bar with direct keyboard shortcut badges.
  - [x] Connect `⌘R`, `⌘⇧A`, `⌘K`, and `⌘2` actions.
- [x] **3.3 Workloads & Activity Stream (Row 3)**
  - [x] Build `running_containers.rs` compact table with inline `Stop` and `Restart` buttons.
  - [x] Build `recent_activity.rs` feed reading live `ActivityFeed` events.
- [x] **3.4 Infrastructure & AI Previews (Row 4)**
  - [x] Build `Image Cache` card linking to Phase 4.
  - [x] Build `Network Topology` card linking to Phase 5.
  - [x] Build `AI Workspace` card linking to Phase 8.
- [x] **3.5 Persistent Status Bar**
  - [x] Display real-time engine health dot, container counts, network state, and system health.
- [x] **3.6 Global Command Palette (`⌘K`)**
  - [x] Implement multi-category search over all 16 navigation sections, containers, and actions.
  - [x] Implement sliding window auto-scroll so `↓` smoothly navigates past Machines to Terminal and Logs.
  - [x] Wire `Enter` key execution and `Escape` key / `ESC` badge dismissal.
  - [x] Add `⌕ Search… ⌘K` trigger button to the window header bar.
- [x] **3.7 Verification & Tests**
  - [x] Add headless test `redesigned_overview_renders_with_real_workloads_and_activity`.
  - [x] Add unit test `selecting_down_scrolls_past_machines_to_terminal`.

---

## 4. AI Guidance & Implementation Prompt

```markdown
### Goal: Verify Phase 2 Overview & Search Integration
1. Verify `OverviewService` aggregates live container states without fabricated metrics.
2. Verify `CommandPalette` responds to `⌘K`, `Escape`, `Enter`, and arrow keys.
3. Verify all 4 rows in the Overview dashboard render responsively without horizontal scroll.
4. Run verification:
   cargo test -p kai-application --lib overview
   cargo test --manifest-path desktop/Cargo.toml --test shell
```

---

## 5. Verification Commands
```bash
cargo test -p kai-domain --lib overview
cargo test -p kai-application --lib overview
cargo test --manifest-path desktop/Cargo.toml --test shell
```
