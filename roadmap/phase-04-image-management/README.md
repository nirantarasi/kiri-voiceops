# Phase 04 — Image Management & Registry Integration

**Milestone:** Local Image Cache, Registries, Pull Progress & Run Shortcuts  
**Status:** `[COMPLETED]`

---

## 1. Objectives & Scope
Provide a complete container image management interface: list local images, pull images from Docker Hub and private registries, remove images, and run images immediately into live containers with one click.

---

## 2. Hexagonal Architecture Specification

- **Domain (`kai-domain`)**:
  - `ContainerImage`: `id`, `repository`, `tag`, `size_bytes`, `created_unix`, `short_id()`, `formatted_size()`.
- **Ports (`kai-domain::ports`)**:
  - `ContainerRuntime` additions:
    - `list_images(&self) -> Result<Vec<ContainerImage>, RuntimeError>`
    - `remove_image(&self, id: &str) -> Result<(), RuntimeError>`
- **Application (`kai-application`)**:
  - `ContainerService` additions: `list_images`, `remove_image`.
- **Adapters (`kai-adapter-kiri`)**:
  - Engine HTTP endpoints:
    - `GET /images/json` (list images)
    - `POST /images/create?fromImage=...` (automatic pull on missing image)
    - `DELETE /images/{id}` (remove image)
- **Presentation (`kai-ui` via Rune Framework)**:
  - `ImagesView`: Table with Repository, Tag, Image ID, Size, Created Time, and action buttons (`Run Container`, `Remove`).
  - `PullImageModal`: Powered by `rune-edit` for text input, and `rune-motion` springs.
  - Integration with Overview dashboard Image Cache card.

---

## 3. Granular Tasks & Subtasks Checklist

- [x] **3.1 Domain Modeling (`kai-domain::image`)**
  - [x] Define `ContainerImage` struct (`id`, `repository`, `tag`, `size_bytes`, `created_unix`).
  - [x] Implement `short_id()` and `formatted_size()`.
  - [x] Add `list_images` and `remove_image` to `ContainerRuntime` in `kai-domain::ports`.
- [x] **3.2 Application Services (`kai-application::containers`)**
  - [x] Implement `list_images` and `remove_image` in `ContainerService`.
- [x] **3.3 Kiri Adapter Implementation (`kai-adapter-kiri`)**
  - [x] Implement `GET /images/json` parser.
  - [x] Implement automatic registry image pull on 404 cache miss.
  - [x] Implement `DELETE /images/{id}`.
- [x] **3.4 Rune Presentation Layer (`kai-ui::images`)**
  - [x] Promote `Images` sidebar navigation from `Planned` to `Live(Section::Images)` (`⌘4`).
  - [x] Build `ImagesView` in `desktop/crates/kai-ui/src/images_view.rs`.
  - [x] Connect `Run Container` button on each image row to open the Create Container modal with the image pre-populated.
  - [x] Connect `Remove` button to delete image and refresh.
- [x] **3.5 Testkit & Verification**
  - [x] Implement `list_images` on `FakeRuntime` in `kai-testkit`.
  - [x] Add headless GPUI test in `desktop/crates/kai-ui/tests/shell.rs` verifying image listing and run actions.
  - [ ] Connect `Run` button on an image row to pre-fill the Container Creation dialog with this image.
  - [ ] Build in-place destructive confirmation for image deletion.
- [ ] **3.5 Testkit & Architecture Verification**
  - [ ] Implement `FakeImageRegistry` in `kai-testkit`.
  - [ ] Add unit tests verifying image size formatting and layer progression.
  - [ ] Add architecture test rule verifying `kai-ui` never touches image registry network adapters directly.

---

## 4. AI Guidance & Implementation Prompt

```markdown
### Goal: Implement Phase 4 Image Management
1. Domain:
   - In `crates/kai-domain/src/image.rs`, implement `Image` entity and `ImageRegistryPort`.
2. Application:
   - In `crates/kai-application/src/images.rs`, implement `ImageService`.
3. Adapter:
   - In `crates/kai-adapter-kiri/src/images.rs`, wire endpoints `GET /images/json` and `POST /images/create`.
4. UI:
   - In `desktop/crates/kai-ui/src/images_view.rs`, build image list table.
   - Update `model.rs` so `Section::Images` is live.
5. Verification:
   cargo test -p kai-application --lib images
   cargo test --manifest-path desktop/Cargo.toml
```

---

## 5. Verification Commands
```bash
cargo test -p kai-domain --lib image
cargo test -p kai-application --lib images
cargo test --manifest-path desktop/Cargo.toml
```
