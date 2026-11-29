# Phase 05 — Storage (Volumes) & Network Management

**Milestone:** Persistent Volume Storage & Software-Defined Container Networks  
**Status:** `[PLANNED]`

---

## 1. Objectives & Scope
Provide complete graphical management for persistent storage volumes and virtual container networks: volume inspection, storage consumption tracking, dangling volume pruning, network topology visualization, network creation (Bridge, Host, Overlay), IPAM configuration, and connecting/disconnecting containers dynamically.

---

## 2. Hexagonal Architecture Specification

- **Domain (`kai-domain`)**:
  - `Volume`: Entity with `name: VolumeName`, `driver: String`, `mountpoint: String`, `created_at: SystemTime`, `size_bytes: Option<u64>`, `attached_containers: Vec<ContainerId>`.
  - `Network`: Entity with `id: NetworkId`, `name: String`, `driver: NetworkDriver` (Bridge, Host, Overlay), `subnet: Option<String>`, `gateway: Option<String>`, `connected_containers: Vec<ContainerId>`.
- **Ports (`kai-domain::ports`)**:
  - `VolumePort`:
    - `list_volumes(&self) -> Result<Vec<Volume>, RuntimeError>`
    - `create_volume(&self, name: &str, driver: Option<&str>) -> Result<Volume, RuntimeError>`
    - `remove_volume(&self, name: &str, force: bool) -> Result<(), RuntimeError>`
    - `prune_volumes(&self) -> Result<Vec<String>, RuntimeError>`
  - `NetworkPort`:
    - `list_networks(&self) -> Result<Vec<Network>, RuntimeError>`
    - `create_network(&self, name: &str, driver: &str, subnet: Option<&str>) -> Result<Network, RuntimeError>`
    - `remove_network(&self, id: &NetworkId) -> Result<(), RuntimeError>`
    - `connect_container(&self, network_id: &NetworkId, container_id: &ContainerId) -> Result<(), RuntimeError>`
    - `disconnect_container(&self, network_id: &NetworkId, container_id: &ContainerId) -> Result<(), RuntimeError>`
- **Application (`kai-application`)**:
  - `VolumeService`: Manages volume creation, inspection, and safe pruning.
  - `NetworkService`: Manages network topology, subnet validation, and dynamic container connection.
- **Adapters (`kai-adapter-kiri`)**:
  - Endpoints: `GET /volumes`, `POST /volumes/create`, `DELETE /volumes/{name}`, `GET /networks`, `POST /networks/create`, `POST /networks/{id}/connect`.
- **Presentation (`kai-ui`)**:
  - `VolumesView`: Volume cards, disk footprint dials, attached container badges, Create Volume modal.
  - `NetworksView`: Network cards, driver badges, IP subnets, connected container pill list, Connect Container dropdown.

---

## 3. Granular Tasks & Subtasks Checklist

- [ ] **3.1 Storage Volumes (`kai-domain::volume`, `kai-application::volumes`)**
  - [ ] Define `Volume` and `VolumeName` value object.
  - [ ] Implement `VolumeService` with safety check refusing removal of mounted volumes.
  - [ ] Implement `VolumePort` in `kai-adapter-kiri`.
  - [ ] Build `VolumesView` in `kai-ui` with disk utilization badges.
  - [ ] Build `CreateVolumeModal` with name and driver selector.
  - [ ] Build "Prune Unused Volumes" quick action with disk savings readout.
- [ ] **3.2 Software-Defined Networks (`kai-domain::network`, `kai-application::networks`)**
  - [ ] Define `Network` entity with IPAM subnets and gateways.
  - [ ] Implement `NetworkPort` in `kai-adapter-kiri`.
  - [ ] Build `NetworksView` in `kai-ui` displaying IP allocations and driver tags.
  - [ ] Build `CreateNetworkModal` with Bridge, Host, and custom subnet inputs.
  - [ ] Implement `ConnectContainerModal` enabling attaching running containers without restarts.
  - [ ] Implement one-click container disconnect.
- [ ] **3.3 UI Navigation Promotion**
  - [ ] Promote `Volumes` and `Networks` sidebar items in `model.rs` from `Planned` to `Live`.
  - [ ] Add `⌘3` shortcut for Volumes and `⌘4` for Networks.
- [ ] **3.4 Testkit & Architecture Verification**
  - [ ] Add `FakeVolumePort` and `FakeNetworkPort` to `kai-testkit`.
  - [ ] Add unit tests for volume pruning and IPAM validation.

---

## 4. AI Guidance & Implementation Prompt

```markdown
### Goal: Implement Phase 5 Volumes and Networks
1. In `crates/kai-domain/src/volume.rs` and `network.rs`, define entities and ports.
2. In `crates/kai-application/src/`, implement `VolumeService` and `NetworkService`.
3. In `crates/kai-adapter-kiri/src/`, wire REST endpoints for volumes and networks.
4. In `desktop/crates/kai-ui/src/`, implement `VolumesView` and `NetworksView`.
5. Run verification:
   cargo test -p kai-application --lib volumes
   cargo test -p kai-application --lib networks
   cargo test --manifest-path desktop/Cargo.toml
```

---

## 5. Verification Commands
```bash
cargo test -p kai-domain -p kai-application -p kai-testkit
cargo test --manifest-path desktop/Cargo.toml
```
