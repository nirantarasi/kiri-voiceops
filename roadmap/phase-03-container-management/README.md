# Phase 03 — Container Management (Deep Lifecycle & Inspection)

**Milestone:** Production-Grade Container Operations, Inspection & Logs  
**Status:** `[IN PROGRESS]` (Core Lifecycle Done · Inspection & Creation Pending)

---

## 1. Objectives & Scope
Upgrade basic container management to production-grade: comprehensive listing with multi-field search and filters, lifecycle controls with in-place destructive confirmation, detailed tabbed container inspection view, environment variable manager, port mapping explorer, container creation modal, and live log stream viewer.

---

## 2. Hexagonal Architecture Specification

- **Domain (`kai-domain`)**:
  - `Container`: Core entity with `id`, `name`, `image`, `state`, `status`, `ports`, `created_unix`.
  - `ContainerDetails`: Extended inspection model (`env_vars`, `mounts`, `labels`, `network_settings`, `restart_policy`).
  - `ContainerStats`: Real-time utilization (`cpu_pct`, `memory_bytes`, `network_rx_tx`, `block_io`).
  - Invariants: Guarded state transitions (e.g. running containers cannot be removed; destructive remove requires explicit confirmation).
- **Ports (`kai-domain::ports`)**:
  - `ContainerRuntime` additions:
    - `inspect_container(id: &ContainerId) -> Result<ContainerDetails, RuntimeError>`
    - `create_container(config: ContainerCreateRequest) -> Result<ContainerId, RuntimeError>`
    - `stream_container_logs(id: &ContainerId) -> Result<Box<dyn Stream<Item = LogLine>>, RuntimeError>`
    - `stream_container_stats(id: &ContainerId) -> Result<Box<dyn Stream<Item = ContainerStats>>, RuntimeError>`
- **Application (`kai-application`)**:
  - Use Cases: `InspectContainer`, `CreateContainer`, `StreamContainerLogs`, `StreamContainerStats`, `PruneContainers`.
- **Adapters (`kai-adapter-kiri`)**:
  - Engine HTTP REST calls:
    - `GET /containers/{id}/json` (Inspect)
    - `POST /containers/create` (Create)
    - `GET /containers/{id}/logs?stdout=true&stderr=true&follow=true` (Logs)
    - `GET /containers/{id}/stats?stream=true` (Stats)
- **Presentation (`kai-ui`)**:
  - `ContainersView`: Table with sorting, filtering, and lifecycle action buttons.
  - `ContainerDetailView`: Tabbed sub-view (Overview, Environment, Mounts, Ports, Raw JSON).
  - `CreateContainerModal`: Image picker, port mapping inputs, environment key-value editor.

---

## 3. Granular Tasks & Subtasks Checklist

- [x] **3.1 Core Container Lifecycle**
  - [x] Container listing table with reactive state updates.
  - [x] Lifecycle action buttons: `Start`, `Stop`, `Restart`, `Pause`, `Resume`.
  - [x] In-place destructive action confirmation ("Confirm remove" / "Cancel").
  - [x] Toggle filter for stopped containers (`⌘⇧A`).
  - [x] Real-time engine event polling and change streaming.
- [ ] **3.2 Container Inspection View**
  - [ ] Define `ContainerDetails` entity and `Mount` value objects in `kai-domain::container`.
  - [ ] Add `inspect_container` method to `ContainerRuntime` port.
  - [ ] Implement `InspectContainer` use case in `kai-application::containers`.
  - [ ] Implement `GET /containers/{id}/json` endpoint parser in `kai-adapter-kiri`.
  - [ ] Build `ContainerDetailView` in `kai-ui` with tabs:
    - [ ] `Configuration`: Command, entrypoint, working directory, restart policy.
    - [ ] `Environment`: Key-value pair explorer with search and copy buttons.
    - [ ] `Mounts`: Volume bindings, host paths, and read-only flags.
    - [ ] `Ports`: Container port to host port mapping table.
    - [ ] `Raw JSON`: Syntax-highlighted JSON viewer with "Copy Raw JSON" button.
  - [ ] Wire clicking container row/name to navigate to the detail page.
- [ ] **3.3 Container Creation Modal Dialog**
  - [ ] Define `ContainerCreateRequest` in `kai-domain`.
  - [ ] Implement `CreateContainer` use case in `kai-application`.
  - [ ] Implement `POST /containers/create` in `kai-adapter-kiri`.
  - [ ] Build `CreateContainerModal` in `kai-ui`:
    - [ ] Image name input with validation.
    - [ ] Container name input (auto-generated placeholder if empty).
    - [ ] Host:Container port mapping rows (`+ Add Port`).
    - [ ] Environment variable key:value editor (`+ Add Env`).
    - [ ] "Create & Start" primary action button.
- [ ] **3.4 Live Logs Streaming Viewer**
  - [ ] Add streaming log port in `kai-domain`.
  - [ ] Implement chunked stdout/stderr demuxing in `kai-adapter-kiri`.
  - [ ] Build virtualized `ContainerLogsView` in `kai-ui` with auto-scroll and pause toggle.
- [ ] **3.5 Real-Time Container Stats Meter**
  - [ ] Implement container CPU/Memory streaming endpoint.
  - [ ] Render live CPU% and RAM usage gauges on the container detail header.

---

## 4. AI Guidance & Implementation Prompt

```markdown
### Goal: Implement Container Inspection Detail View (Phase 3)
1. Domain:
   - In `crates/kai-domain/src/container.rs`, define `ContainerDetails` struct with `env: Vec<String>`, `mounts: Vec<MountPoint>`, and `raw_json: String`.
   - Add `fn inspect_container(&self, id: &ContainerId) -> Result<ContainerDetails, RuntimeError>` to `ContainerRuntime` in `ports.rs`.
2. Application:
   - In `crates/kai-application/src/containers.rs`, implement `InspectContainer` use case.
3. Adapter:
   - In `crates/kai-adapter-kiri/src/lib.rs`, call `GET /containers/{id}/json` and parse inspect response.
4. UI:
   - In `desktop/crates/kai-ui/src/container_detail.rs`, build tabbed detail view.
   - Wire container name click in `containers_view` to route to `ContainerDetail`.
5. Run tests:
   cargo test -p kai-application --lib containers
   cargo test --manifest-path desktop/Cargo.toml
```

---

## 5. Verification Commands
```bash
cargo test -p kai-domain --lib container
cargo test -p kai-application --lib containers
cargo test --manifest-path desktop/Cargo.toml
```
