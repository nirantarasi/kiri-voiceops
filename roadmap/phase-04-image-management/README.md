# Phase 04 — Image Management & Registry Integration

**Milestone:** Local Image Cache, Registries, Pull Progress & BuildKit  
**Status:** `[PLANNED]`

---

## 1. Objectives & Scope
Provide a complete container image management interface: list local images, visualize image layer trees, pull images from Docker Hub and private registries with layer-by-layer progress bars, tag images, remove images, and build images from Dockerfiles with live streaming build logs.

---

## 2. Hexagonal Architecture Specification

- **Domain (`kai-domain`)**:
  - `Image`: Entity with `id: ImageId`, `repo_tags: Vec<String>`, `size_bytes: u64`, `created_at: SystemTime`.
  - `ImageLayer`: Value object with `digest`, `size_bytes`, `instruction`.
  - `RegistryAuth`: Value object with `server_address`, `username`, `password_token`.
- **Ports (`kai-domain::ports`)**:
  - `ImageRegistryPort`:
    - `list_images(&self) -> Result<Vec<Image>, RuntimeError>`
    - `pull_image(&self, image: &str, progress_tx: Sender<PullProgress>) -> Result<(), RuntimeError>`
    - `tag_image(&self, id: &ImageId, repo: &str, tag: &str) -> Result<(), RuntimeError>`
    - `remove_image(&self, id: &ImageId, force: bool) -> Result<(), RuntimeError>`
    - `build_image(&self, context_path: &Path, dockerfile: &str, log_tx: Sender<String>) -> Result<ImageId, RuntimeError>`
- **Application (`kai-application`)**:
  - `ImageService`: Orchestrates `ListImages`, `PullImageWithProgress`, `BuildDockerfile`, `PruneDanglingImages`.
- **Adapters (`kai-adapter-kiri`)**:
  - Engine HTTP endpoints:
    - `GET /images/json`
    - `POST /images/create?fromImage=...` (streaming pull progress JSON)
    - `POST /images/{id}/tag`
    - `DELETE /images/{id}`
    - `POST /build`
- **Presentation (`kai-ui`)**:
  - `ImagesView`: Table with Repository, Tag, Image ID, Size, Created Time, and action buttons (`Run`, `Tag`, `Delete`).
  - `PullImageModal`: Text input with autocomplete, registry picker, and multi-layer progress bar.
  - `ImageDetailView`: Layer tree inspection, environment variables, command history.

---

## 3. Granular Tasks & Subtasks Checklist

- [ ] **3.1 Domain Modeling (`kai-domain::image`)**
  - [ ] Define `ImageId` value object (validating 64-character SHA256 hex or short 12-char hex).
  - [ ] Define `Image` entity and `ImageLayer` structs.
  - [ ] Define `PullProgress` domain events (`Downloading`, `Extracting`, `Complete`).
  - [ ] Define `ImageRegistryPort` in `kai-domain::ports`.
- [ ] **3.2 Application Services (`kai-application::images`)**
  - [ ] Implement `ImageService` use cases (`list_images`, `pull_image`, `tag_image`, `delete_image`).
  - [ ] Implement safety check refusing removal of images actively used by running containers unless `force` is set.
  - [ ] Implement dangling image identification for one-click cache pruning.
- [ ] **3.3 Kiri Adapter Implementation (`kai-adapter-kiri::images`)**
  - [ ] Implement `GET /images/json` parser.
  - [ ] Implement streaming chunk parser for `POST /images/create` layer downloads.
  - [ ] Implement `DELETE /images/{id}`.
- [ ] **3.4 GPUI Presentation Layer (`kai-ui::images`)**
  - [ ] Promote `Images` sidebar navigation from `Planned` to `Live(Section::Images)`.
  - [ ] Build `ImagesView` table with search bar by repository or tag name.
  - [ ] Build `PullImageModal` with live multi-layer download progress bars.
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
