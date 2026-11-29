# Phase 16 — Production Hardening, Signing & Distribution

**Milestone:** Enterprise Quality, Apple Code Signing, Notarization & Auto-Update  
**Status:** `[PLANNED]`

---

## 1. Objectives & Scope
Prepare Kai Desktop for global production release: CPU and memory profiling, GPU rendering optimizations, startup time reduction (<500ms), automated Apple Developer code signing and notarization via CI, non-intrusive auto-update system, Homebrew cask formula management, and user onboarding.

---

## 2. Hexagonal Architecture Specification

- **Domain (`kai-domain`)**:
  - `AppVersion`: Value object with semver parsing, comparison, and release channel (`Stable`, `Beta`, `Nightly`).
  - `UpdateCheckResult`: Value object with new version availability, changelog markdown, and download URL.
- **Ports (`kai-domain::ports`)**:
  - `UpdateServicePort`:
    - `check_for_updates(&self) -> Result<UpdateCheckResult, RuntimeError>`
    - `download_and_verify(&self, update: &UpdateCheckResult) -> Result<PathBuf, RuntimeError>`
- **Application (`kai-application`)**:
  - `ReleaseService`: Manages background update checks, version comparisons, and release notes retrieval.
- **Adapters (`xtask`, `.github/workflows`)**:
  - Packaging engine in `xtask/src/kai.rs`.
  - Apple Developer ID Application code signing and `xcrun notarytool` notarization in GitHub Actions.
  - Homebrew cask updater script.
- **Presentation (`kai-ui`)**:
  - Update notification banner in status bar.
  - Interactive "What's New" release notes modal on first launch of a new version.

---

## 3. Granular Tasks & Subtasks Checklist

- [ ] **3.1 Performance Profiling & Optimization**
  - [ ] Profile memory usage over 24 hours of continuous operation (verifying zero GPUI view leaks).
  - [ ] Optimize cold-start initialization to achieve window appearance within 500ms.
  - [ ] Profile GPU frame times ensuring constant 60/120 FPS on Apple Silicon displays.
- [ ] **3.2 Apple Code Signing & Notarization**
  - [ ] Configure Apple Developer certificate signing in `xtask/src/kai.rs`.
  - [ ] Configure hardened runtime with virtualization entitlements for Kiri and Kai.
  - [ ] Automate `xcrun notarytool` submission and ticket stapling in `.github/workflows/kai-macos.yml`.
  - [ ] Verify Gatekeeper acceptance without "unidentified developer" warnings.
- [ ] **3.3 Packaging & Distribution**
  - [ ] Automated DMG builder (`Kai-<version>-arm64.dmg`) with drag-to-Applications layout and custom volume icon.
  - [ ] Universal binary support (Apple Silicon `aarch64` and Intel `x86_64`).
  - [ ] Homebrew Cask formula automation (`Casks/kai.rb`).
- [ ] **3.4 Auto-Update Mechanism**
  - [ ] Background check against GitHub Releases API.
  - [ ] Signature verification (Ed25519) before applying updates.
  - [ ] Non-intrusive notification badge in status bar.
- [ ] **3.5 Documentation & Onboarding**
  - [ ] User documentation and keyboard shortcut cheat sheet.
  - [ ] Clean first-launch onboarding walkthrough.

---

## 4. AI Guidance & Implementation Prompt

```markdown
### Goal: Verify Phase 16 Production Release Pipeline
1. Work in `xtask/src/kai.rs` and `.github/workflows/kai-macos.yml`.
2. Ensure `cargo xtask kai-dmg` builds, signs, notarizes, and staples `Kai-<version>-arm64.dmg`.
3. Verify Homebrew cask formula matches latest release artifacts.
4. Profile cold start performance and document findings.
```

---

## 5. Verification Commands
```bash
cargo test -p kai-domain -p kai-application -p kai-testkit
cargo test --manifest-path desktop/Cargo.toml
cargo xtask kai-dmg
```
