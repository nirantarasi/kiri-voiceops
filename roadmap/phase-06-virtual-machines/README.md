# Phase 06 — Virtual Machines & Virtualization Management

**Milestone:** Native Apple Silicon Virtualization (Apple VZ), Rosetta 2 x86_64 & Memory Ballooning  
**Status:** `[PLANNED]`

---

## 1. Deep Research: Real-World Docker VM Pain Points Solved by Kai

From top reported issues on [docker/for-mac](https://github.com/docker/for-mac/issues) (such as `#17`, `#371`, `#1260`, `#2076`, `#6865`):

### Pain Point 1: Severe Clock Drift on MacBook Sleep / Wake
- **The Issue**: When a MacBook lid is closed, the hypervisor suspends hardware timer interrupts. When the laptop wakes up hours later, the Linux guest VM clock remains frozen at the sleep timestamp.
  - **Catastrophic Impact**: TLS handshakes fail with `certificate expired` or `not yet valid`; AWS SDKs, S3, and STS fail with `RequestTimeTooSkewed`; OAuth login flows fail; Git HTTPS clones fail.
- **How Kai & Kiri Resolve This**:
  - Kiri configures a paravirtualized PTP hardware clock (`ptp_kvm`) and hooks into macOS `NSWorkspace.willSleepNotification` and `didWakeNotification`.
  - On wake, Kiri executes an instantaneous kernel clock synchronization (`hwclock -s` / `clock_settime(CLOCK_REALTIME)`) ensuring 0-millisecond time skew before any container request executes.

### Pain Point 2: Virtual Disk Bloating to 100GB+ Without Reclaiming Space
- **The Issue**: Developers delete 50GB of images and run `docker system prune -a`, but the disk file (`Docker.raw` / `data.img`) remains 80GB–120GB on macOS APFS storage. Developers on 256GB MacBooks constantly run out of disk space.
- **How Kai & Kiri Resolve This**:
  - Kiri attaches virtual disks via Apple VZ's native discard-enabled attachments (`VZDiskImageStorageDeviceAttachment`).
  - When containers or files are removed inside the guest Linux microVM, Kiri issues asynchronous `fstrim` commands, punching holes in the sparse APFS file and returning SSD blocks directly to macOS in real-time.

### Pain Point 3: RAM Hoarding (Lack of Dynamic Memory Ballooning)
- **The Issue**: Allocating 8GB to Docker Desktop locks away 8GB of macOS RAM permanently, even when all containers are stopped and idle. This causes macOS memory pressure to turn yellow/red and triggers sluggish SSD swapping.
- **How Kai & Kiri Resolve This**:
  - Kiri integrates Apple VZ's Virtio memory balloon device (`VZVirtioTraditionalMemoryBalloonDevice`).
  - When container memory usage drops, Kiri inflates the memory balloon inside the guest Linux kernel, releasing unused physical RAM back to macOS. When workloads scale up, the balloon automatically deflates.

### Pain Point 4: Slow Legacy x86_64 Emulation on Apple Silicon
- **The Issue**: Running AMD64/x86_64 container images on M1/M2/M3 Macs via QEMU user emulation is painfully slow (up to 10× slower than native ARM64).
- **How Kai & Kiri Resolve This**:
  - Kiri integrates Apple's native **Rosetta 2 Linux Directory Share** (`VZLinuxRosettaDirectoryShare`).
  - x86_64 ELF binaries run via Apple's Ahead-Of-Time (AOT) and JIT Rosetta translation engine inside the Linux guest, achieving 70%–90% of native ARM64 speeds.

---

## 2. Hexagonal Architecture Specification

- **Domain (`kai-domain::machine`)**:
  - `VirtualMachine`: Entity with `id: VmId`, `name: String`, `state: VmState` (`Stopped`, `Starting`, `Running`, `Paused`, `Error`), `ip_address: Option<String>`.
  - `VmHardwareConfig`: Value object with `vcpus: u32` (1–16), `memory_bytes: u64` (1–64 GiB), `disk_size_bytes: u64`, `rosetta_enabled: bool`, `balloon_enabled: bool`, `shared_folders: Vec<SharedFolder>`.
  - `ClockSyncReport`: Value object recording host time vs guest time delta and sync latency.
- **Ports (`kai-domain::ports`)**:
  - `VirtualMachineRuntime`:
    - `list_vms(&self) -> Result<Vec<VirtualMachine>, RuntimeError>`
    - `create_vm(&self, name: &str, config: VmHardwareConfig) -> Result<VmId, RuntimeError>`
    - `start_vm(&self, id: &VmId) -> Result<(), RuntimeError>`
    - `stop_vm(&self, id: &VmId, force: bool) -> Result<(), RuntimeError>`
    - `pause_vm(&self, id: &VmId) -> Result<(), RuntimeError>`
    - `resume_vm(&self, id: &VmId) -> Result<(), RuntimeError>`
    - `delete_vm(&self, id: &VmId) -> Result<(), RuntimeError>`
    - `sync_guest_clock(&self, id: &VmId) -> Result<ClockSyncReport, RuntimeError>`
    - `compact_disk(&self, id: &VmId) -> Result<u64, RuntimeError>` (reclaimed bytes)
- **Application (`kai-application::machines`)**:
  - `VmService`: Manages VM provisioning, sleep/wake clock synchronization hooks, and dynamic memory balloon thresholds.
- **Adapters (`crates/kai-adapter-vmm`)**:
  - Safe Rust adapter interfacing directly with macOS `Virtualization.framework` (Apple VZ) via `objc2-virtualization`.
  - VirtioFS directory sharing and Rosetta 2 translation mounts.
- **Presentation (`kai-ui`)**:
  - `MachinesView`: High-density VM cards displaying status dot, vCPU/RAM meters, IP address, and controls (`Start`, `Stop`, `Pause`, `SSH Terminal`, `Compact Disk`).
  - `VmConfigModal`: Hardware sliders for vCPU, RAM, disk allocation, and toggles for Rosetta 2, memory ballooning, and VirtioFS sharing.

---

## 3. Granular Tasks & Subtasks Checklist

- [ ] **3.1 VM Domain Modeling (`kai-domain::machine`)**
  - [ ] Define `VirtualMachine` entity and `VmState` lifecycle state machine.
  - [ ] Define `VmHardwareConfig` with strict bounds (1–16 vCPUs, 1–64 GiB RAM).
  - [ ] Define `VirtualMachineRuntime` port in `kai-domain::ports`.
- [ ] **3.2 VMM Adapter Layer (`crates/kai-adapter-vmm`)**
  - [ ] Create crate `kai-adapter-vmm` implementing `VirtualMachineRuntime`.
  - [ ] Integrate macOS `objc2-virtualization` (VZVirtualMachine, VZVirtualMachineConfiguration).
  - [ ] Implement VirtioFS shared directory configuration.
  - [ ] Implement Rosetta 2 Linux binary translation directory configuration.
  - [ ] Implement TRIM / discard pass-through for virtual APFS disk compaction.
  - [ ] Implement sleep/wake event listener triggering guest time synchronization.
  - [ ] Add architecture test rule in `kai-testkit` classifying `kai-adapter-vmm` as an Adapter.
- [ ] **3.3 Application Orchestration (`kai-application::machines`)**
  - [ ] Implement `VmService` handling state transitions, graceful shutdown timeouts, and force stop.
  - [ ] Implement automatic post-wake clock drift correction.
- [ ] **3.4 GPUI Presentation Layer (`kai-ui::machines`)**
  - [ ] Promote `Machines` sidebar item in `model.rs` from `Planned` to `Live`.
  - [ ] Build `MachinesView` with VM card grid and live hardware dials.
  - [ ] Build `VmConfigModal` with interactive sliders, Rosetta toggle, and VirtioFS folder picker.
  - [ ] Connect `Terminal` button to launch a direct shell into the VM.
- [ ] **3.5 Testkit & Mock Verification**
  - [ ] Build `FakeVmRuntime` in `kai-testkit`.
  - [ ] Unit tests verifying hardware boundary validation (rejecting 0 vCPUs or 0 RAM).

---

## 4. AI Guidance & Implementation Prompt

```markdown
### Goal: Implement Phase 6 Virtual Machine Management with Apple VZ
Work across `crates/kai-domain`, `crates/kai-application`, `crates/kai-adapter-vmm`, and `desktop/crates/kai-ui`.

Requirements:
1. Domain:
   - In `crates/kai-domain/src/machine.rs`, define `VirtualMachine` and `VirtualMachineRuntime`.
2. Application:
   - In `crates/kai-application/src/machines.rs`, implement `VmService`.
3. Adapter:
   - In `crates/kai-adapter-vmm/`, wire communication with Apple's Virtualization.framework APIs.
   - Configure Rosetta 2 x86 translation mount and discard-enabled disk storage.
4. UI:
   - In `desktop/crates/kai-ui/src/machines_view.rs`, build VM cards and configuration modal.
   - Update `model.rs` so Section::Machines is Live.
5. Verification:
   cargo test -p kai-application --lib machines
   cargo test --manifest-path desktop/Cargo.toml
```

---

## 5. Verification Commands
```bash
cargo test -p kai-domain --lib machine
cargo test -p kai-application --lib machines
cargo test -p kai-testkit --test architecture
```
