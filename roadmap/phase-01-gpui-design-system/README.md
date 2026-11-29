# Phase 01 — Native Desktop Foundation & Reusable Design System (Rune Framework)

**Milestone:** Native 120Hz GPU Desktop Shell & UI Component Library  
**Status:** `[COMPLETED / RUNE ARCHITECTURE ADOPTED]`

---

## 1. Objectives & Scope
Construct a high-performance native macOS desktop application powered by the **Rune Framework** (`/Users/vinaykumarva/aisi/kiri/rune` — wgpu + winit, Apple Metal 120Hz springs, native text editing via `rune-edit`, and components via `rune-kit`). Deliver a reusable, accessible design-system component library, dark/light theme switching, responsive flexbox layout, and global keyboard shortcuts.

### Why Rune for Kai Desktop
1. **Zero Text-Input Quirks (`rune-edit`)**: Provides production-grade `TextEdit` handling full selection (`⌘A`), clipboard copying (`⌘C`), pasting (`⌘V`), undo/redo history, and native IME composition out-of-the-box.
2. **120Hz Apple Metal Springs (`rune-motion` + `rune-gpu`)**: Analytic GPU-driven springs eliminate UI animation stutter on ProMotion displays.
3. **Headless Agent Testing**: Full support for headless PNG frame rendering and element tree inspection, enabling AI coding agents to test and verify UI regressions autonomously.
4. **Native Diagrams (`rune-mermaid`)**: 17 built-in Mermaid diagram renderers ready for Phase 10 Visual Workflows and Phase 11 Topology visualization.

---

## 2. Hexagonal Architecture Specification

- **Domain (`kai-domain`)**:
  - Color and theme tokens (0xRRGGBB hex values independent of presentation types).
- **Application (`kai-application`)**:
  - `ThemePreference` (`System`, `Light`, `Dark`).
  - Layout preferences and state caching ports.
- **Presentation (`kai-ui`)**:
  - Components (`kai-ui::components`):
    - `Button`: Primary, Secondary, Ghost, Danger states; Sm/Md/Lg sizes; busy/disabled indicators.
    - `Badge`: Ok, Warn, Danger, Accent, Info, Muted variants; Pill, Subtle, Dot styles.
    - `Card`: Container card with uppercase title, action slot, and styled surface.
    - `Modal`: Centered dialog modal with backdrop blur, header, body slot, and footer action buttons.
    - `TextInput`: Full text editing with focus tracking, cursor drawing, selection, and copy/paste.
    - `NoticeBanner`: Dismissable alert banners (Done, Failed, Warning, Info) with quick Copy action.
    - `SplitPanel`: Horizontal and vertical pane layouts with theme-aware dividers.
  - Theme Engine (`theme.rs`): Resolves OS appearance to token table with primary purple accent (`0x8b5cf6`).
  - Shell (`shell.rs`): Manages navigation, sidebar, content views, header bar, and status bar.
- **Composition Root (`kai-desktop`)**:
  - Application startup delegate opening native macOS window safely on main runloop turn.
  - Logging to `~/Library/Logs/Kai/kai.log`.

---

## 3. Granular Tasks & Subtasks Checklist

- [x] **3.1 Window Lifecycle & Native Host**
  - [x] Integrate `gpui-ce 0.3.0` in `desktop/Cargo.toml`.
  - [x] Implement safe asynchronous window launch in `kai-desktop` avoiding main-thread deadlocks.
  - [x] Configure standard macOS window bounds (1080x720) and minimum constraints.
- [x] **3.2 Theme Engine**
  - [x] Implement dark theme token palette (`0x0f1117` bg, `0x161922` surface, `0x8b5cf6` purple accent).
  - [x] Implement light theme token palette (`0xffffff` bg, `0xf7f8fa` surface, `0x7c3aed` purple accent).
  - [x] Implement automatic window appearance listener (`observe_window_appearance`).
- [x] **3.3 Reusable Design System Primitives (`kai-ui/src/components/`)**
  - [x] `button.rs`: Variant styling, size tiers, busy spinner indicator (`…`), disabled cursor state.
  - [x] `badge.rs`: Color status indicators, dot indicator helper (`status_dot`).
  - [x] `card.rs`: Header title, trailing action slot, responsive flex body.
  - [x] `modal.rs`: Centered dialog box, backdrop overlay, title/subtitle, footer action bar.
  - [x] `input.rs`: Search input with `⌕` prefix, placeholder text, and width controls.
  - [x] `notice.rs`: Status notice banners with icon tags and dismiss triggers.
  - [x] `split_panel.rs`: Multi-pane layouts with configurable dividers.
- [x] **3.4 Shell Integration**
  - [x] Implement sidebar navigation with grouped sections and planned phase badges (`P4`–`P15`).
  - [x] Implement top header bar with live section title and search trigger button.
  - [x] Implement bottom infrastructure status bar with live status dot.
- [x] **3.5 Headless Component Testing**
  - [x] Build `tests/components.rs` with `ComponentGallery` rendering all components in Dark and Light themes.
  - [x] Build `tests/shell.rs` verifying section switching and window drawing.

---

## 4. AI Guidance & Implementation Prompt

```markdown
### Goal: Verify Phase 1 Design System & Shell
1. Work in `desktop/crates/kai-ui/`.
2. Ensure all UI components read from `theme.rs` tokens (never hardcoded colors).
3. Verify click handlers use `cx.listener` and mutate state on the UI thread.
4. Execute test suite:
   cargo test --manifest-path desktop/Cargo.toml --test components
   cargo test --manifest-path desktop/Cargo.toml --test shell
```

---

## 5. Verification Commands
```bash
cargo test --manifest-path desktop/Cargo.toml --test components
cargo test --manifest-path desktop/Cargo.toml --test shell
```
