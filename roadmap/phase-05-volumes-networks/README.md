# Phase 05 — Storage (Volumes) & Network Management

**Milestone:** High-Performance VirtioFS Storage, Permission Translation & VPN-Resilient Networking  
**Status:** `[PLANNED]`

---

## 1. Deep Research: Real-World Docker Storage & Network Pain Points Solved by Kai

From real-world developer surveys and top issues on [docker/for-mac](https://github.com/docker/for-mac/issues):

### Pain Point 1: macOS Bind Mount Filesystem Slowness (`node_modules`, `target/`)
- **The Issue**: On macOS, mounting a source directory into a container has historically suffered massive performance degradation (up to 10×–20× slower than native Linux). Projects with thousands of files (e.g. `npm install`, Rust `cargo build`, PHP Composer) cause high CPU usage, fan noise, and battery drain due to FUSE context-switching overhead across the hypervisor boundary.
- **How Kai & Kiri Resolve This**:
  - Kiri utilizes Apple's native **VirtioFS** with aggressive dentry caching and direct page-cache sharing.
  - Kai provides an automatic **I/O Optimizer**: when Kai detects high-churn directories like `node_modules`, `target/`, or `.cache` inside bind mounts, it recommends or automatically creates a high-speed in-memory or named volume overlay.

### Pain Point 2: File Permission & Ownership Mismatches (UID 501 vs UID 0 / 1000)
- **The Issue**: Containers writing files to a host-mounted directory create files owned by `root` (UID 0) or container user (UID 1000). Developers on macOS (UID 501) suddenly cannot edit, commit, or delete these files in VS Code / Finder without running `sudo chown -R 501:20 .`.
- **How Kai & Kiri Resolve This**:
  - Kiri's VirtioFS transport transparently maps all container file operations to the host user's UID (501) and GID (20/staff). Files created inside the container are instantly readable and editable by the macOS developer without permissions errors.

### Pain Point 3: Corporate VPN & Tailscale DNS Breakage
- **The Issue**: When developers connect to corporate VPNs (Cisco AnyConnect, Palo Alto GlobalProtect, Cloudflare WARP, or Tailscale), Docker's embedded DNS server (`127.0.0.11`) breaks. Containers fail to resolve internal company domains or public internet with `getaddrinfo EAI_AGAIN`.
- **How Kai & Kiri Resolve This**:
  - Kiri's networking layer reads macOS system configuration (`scutil --dns`) dynamically and routes DNS lookups through active VPN split tunnels and host resolvers without requiring static `/etc/resolv.conf` hacks.

### Pain Point 4: Ghost Port Listeners (`bind: address already in use`)
- **The Issue**: When a container abruptly stops or restarts, Docker's host port proxy occasionally fails to close its listening socket, locking port 8080 or 5432 and failing subsequent runs.
- **How Kai & Kiri Resolve This**:
  - Kai includes real-time **Port Conflict Detection**: scans host TCP listeners before issuing launch commands, identifies the holding process, and provides a one-click socket release or port remap.

---

## 2. Hexagonal Architecture Specification

- **Domain (`kai-domain`)**:
  - `Volume`: Entity with `name: VolumeName`, `driver: String`, `mountpoint: String`, `created_at: SystemTime`, `size_bytes: Option<u64>`, `attached_containers: Vec<ContainerId>`, `is_orphaned: bool`.
  - `Network`: Entity with `id: NetworkId`, `name: String`, `driver: NetworkDriver` (Bridge, Host, Macvlan), `subnet: Option<String>`, `gateway: Option<String>`, `connected_containers: Vec<ContainerSummary>`.
  - `PortBindingInspection`: Entity with `host_port: u16`, `container_port: u16`, `protocol: Protocol`, `conflicting_pid: Option<u32>`, `conflicting_process_name: Option<String>`.
- **Ports (`kai-domain::ports`)**:
  - `VolumePort`:
    - `list_volumes(&self) -> Result<Vec<Volume>, RuntimeError>`
    - `create_volume(&self, name: &str, driver: Option<&str>) -> Result<Volume, RuntimeError>`
    - `remove_volume(&self, name: &str, force: bool) -> Result<(), RuntimeError>`
    - `prune_volumes(&self) -> Result<VolumePruneReport, RuntimeError>`
  - `NetworkPort`:
    - `list_networks(&self) -> Result<Vec<Network>, RuntimeError>`
    - `create_network(&self, req: NetworkCreateRequest) -> Result<Network, RuntimeError>`
    - `remove_network(&self, id: &NetworkId) -> Result<(), RuntimeError>`
    - `connect_container(&self, net_id: &NetworkId, cid: &ContainerId) -> Result<(), RuntimeError>`
    - `disconnect_container(&self, net_id: &NetworkId, cid: &ContainerId) -> Result<(), RuntimeError>`
- **Application (`kai-application`)**:
  - `VolumeService`: Calculates real disk footprint, identifies orphaned volumes, safely prunes unused storage.
  - `NetworkService`: Manages network topology, validates subnet CIDRs, checks host port availability.
- **Adapters (`kai-adapter-kiri`)**:
  - Endpoints: `GET /volumes`, `POST /volumes/create`, `DELETE /volumes/{name}`, `POST /volumes/prune`, `GET /networks`, `POST /networks/create`, `DELETE /networks/{id}`, `POST /networks/{id}/connect`.
- **Presentation (`kai-ui` via Rune Framework)**:
  - `VolumesView`: Volume cards with real disk space consumed, container badge chips, "Prune Orphaned Volumes" button powered by `rune-kit`.
  - `NetworksView`: Visual network topology rendered with **`rune-mermaid`** (graph of bridges, gateways, and attached container nodes with live IP indicators).
  - `PortConflictModal`: Modal powered by `rune-core` state machine and `rune-edit` remapping input, showing conflicting process PID and suggesting alternative available port.

---

## 3. Granular Tasks & Subtasks Checklist

- [ ] **3.1 Storage Volumes (`kai-domain::volume`, `kai-application::volumes`)**
  - [ ] Define `Volume`, `VolumeName`, and `VolumePruneReport`.
  - [ ] Implement `VolumePort` in `kai-domain::ports`.
  - [ ] Implement `VolumeService` in `kai-application` with protection against deleting volumes attached to running containers.
  - [ ] Wire `/volumes` endpoints in `kai-adapter-kiri`.
  - [ ] Build `VolumesView` in `kai-ui` using `rune-kit` with disk usage breakdown.
  - [ ] Build `CreateVolumeModal` with `rune-edit` name and driver selector.
  - [ ] Build "Prune Unused Volumes" action with estimated disk space savings.
- [ ] **3.2 Software-Defined Networks (`kai-domain::network`, `kai-application::networks`)**
  - [ ] Define `Network`, `NetworkId`, `NetworkDriver`, `IpamSubnet`.
  - [ ] Implement `NetworkPort` in `kai-domain::ports`.
  - [ ] Implement `NetworkService` in `kai-application`.
  - [ ] Wire `/networks` endpoints in `kai-adapter-kiri`.
  - [ ] Build `NetworksView` in `kai-ui` displaying visual topology with `rune-mermaid`.
  - [ ] Build `CreateNetworkModal` with Bridge, Host, and custom subnet inputs.
  - [ ] Build `ConnectContainerModal` enabling attaching running containers without restarts.
- [ ] **3.3 Port Conflict Detection & Resolution**
  - [ ] Implement pre-flight port scanner verifying `0.0.0.0:<port>` is unallocated before starting a container.
  - [ ] Build `PortConflictModal` displaying the owning PID and a "Remap Port" button.
- [ ] **3.4 UI Navigation Promotion**
  - [ ] Promote `Volumes` (`⌘3`) and `Networks` (`⌘4`) sidebar items in `model.rs` from `Planned` to `Live`.
- [ ] **3.5 Testkit & Automated Verification**
  - [ ] Add `FakeVolumePort` and `FakeNetworkPort` in `kai-testkit`.
  - [ ] Unit tests for volume pruning and port collision detection.

---

## 4. AI Guidance & Implementation Prompt

```markdown
### Goal: Implement Phase 5 Volumes, Networks & Port Management
Work across `crates/kai-domain`, `crates/kai-application`, `crates/kai-adapter-kiri`, and `desktop/crates/kai-ui`.

Requirements:
1. Domain:
   - In `crates/kai-domain/src/volume.rs`, define `Volume` entity with disk usage and attached containers.
   - In `crates/kai-domain/src/network.rs`, define `Network` entity with subnets and drivers.
   - Define `VolumePort` and `NetworkPort` in `kai-domain::ports`.
2. Application:
   - In `crates/kai-application/src/volumes.rs` and `networks.rs`, implement application services.
   - Guard against removing volumes or networks actively in use.
3. Adapter:
   - In `crates/kai-adapter-kiri/src/volumes.rs` and `networks.rs`, implement Kiri REST endpoints.
4. Presentation:
   - In `desktop/crates/kai-ui/src/volumes_view.rs` and `networks_view.rs`, build GPUI views.
   - Update `model.rs` so Sections are Live.
5. Verification:
   cargo test -p kai-application --lib volumes
   cargo test -p kai-application --lib networks
   cargo test --manifest-path desktop/Cargo.toml
```

---

## 5. Verification Commands
```bash
cargo test -p kai-domain --lib volume
cargo test -p kai-application --lib volumes
cargo test -p kai-domain --lib network
cargo test -p kai-application --lib networks
cargo test --manifest-path desktop/Cargo.toml
```
