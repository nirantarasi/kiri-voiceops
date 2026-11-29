# Phase 06 — Virtual Machines & Virtualization Management

**Milestone:** Native macOS Virtualization Framework (Apple VZ) & MicroVMs  
**Status:** `[PLANNED]`

---

## 1. Objectives & Scope
Manage native Linux virtual machines and microVMs directly within Kai using Apple's `Virtualization.framework` (via safe Rust bindings) and Kiri's internal VMM supervisor. Configure vCPU cores, memory limits, virtual NVMe disks, Rosetta 2 x86_64 translation, and VirtioFS shared folder mounts.

---

## 2. Hexagonal Architecture Specification

- **Domain (`kai-domain`)**:
  - `VirtualMachine`: Entity with `id: VmId`, `name: String`, `state: VmState` (`Stopped`, `Starting`, `Running`, `Paused`, `Error`), `ip_address: Option<String>`.
  - `VmHardwareConfig`: Value object with `vcpus: u32`, `memory_bytes: u64`, `disk_size_bytes: u64`, `rosetta_enabled: bool`, `shared_folders: Vec<SharedFolder>`.
- **Ports (`kai-domain::ports`)**:
  - `VirtualMachineRuntime`:
    - `list_vms(&self) -> Result<Vec<VirtualMachine>, RuntimeError>`
    - `create_vm(&self, name: &str, config: VmHardwareConfig) -> Result<VmId, RuntimeError>`
    - `start_vm(&self, id: &VmId) -> Result<(), RuntimeError>`
    - `stop_vm(&self, id: &VmId, force: bool) -> Result<(), RuntimeError>`
    - `pause_vm(&self, id: &VmId) -> Result<(), RuntimeError>`
    - `resume_vm(&self, id: &VmId) -> Result<(), RuntimeError>`
    - `delete_vm(&self, id: &VmId) -> Result<(), RuntimeError>`
- **Application (`kai-application`)**:
  - `VmService`: Manages VM provisioning, lifecycle state transitions, and hardware reconfigurations.
- **Adapters (`kai-adapter-vmm`)**:
  - Safe Rust adapter interfacing with macOS `Virtualization.framework` (Apple VZ) or Kiri's internal VMM supervisor (`crates/kiri-vmm`).
- **Presentation (`kai-ui`)**:
  - `MachinesView`: High-density VM cards displaying status dot, vCPU/RAM meters, IP address, and controls (`Start`, `Stop`, `Pause`, `SSH Terminal`).
  - `VmConfigModal`: Hardware sliders for vCPU, RAM, disk allocation, and toggles for Rosetta 2 and VirtioFS sharing.

---

## 3. Granular Tasks & Subtasks Checklist

- [ ] **3.1 VM Domain Modeling (`kai-domain::machine`)**
  - [ ] Define `VirtualMachine` entity and `VmState` lifecycle state machine.
  - [ ] Define `VmHardwareConfig` with minimum and maximum bounds (1–16 vCPUs, 1–64 GiB RAM).
  - [ ] Define `VirtualMachineRuntime` port in `kai-domain::ports`.
- [ ] **3.2 VMM Adapter Layer (`crates/kai-adapter-vmm`)**
  - [ ] Create crate `kai-adapter-vmm` implementing `VirtualMachineRuntime`.
  - [ ] Integrate macOS `objc2-virtualization` (VZVirtualMachine, VZVirtualMachineConfiguration).
  - [ ] Implement VirtioFS shared directory configuration.
  - [ ] Implement Rosetta 2 Linux binary translation directory configuration.
  - [ ] Add architecture test rule in `kai-testkit` classifying `kai-adapter-vmm` as an Adapter.
- [ ] **3.3 Application Orchestration (`kai-application::machines`)**
  - [ ] Implement `VmService` handling state transitions, graceful shutdown timeouts, and force stop.
- [ ] **3.4 GPUI Presentation Layer (`kai-ui::machines`)**
  - [ ] Promote `Machines` sidebar item in `model.rs` from `Planned` to `Live`.
  - [ ] Build `MachinesView` with VM card grid and hardware gauges.
  - [ ] Build `VmConfigModal` with interactive sliders and folder picker.
  - [ ] Connect `Terminal` button to launch a shell into the VM.
- [ ] **3.5 Testkit & Mock Verification**
  - [ ] Build `FakeVmRuntime` in `kai-testkit`.
  - [ ] Unit tests verifying hardware boundary validation (rejecting 0 vCPUs or 0 RAM).

---

## 4. AI Guidance & Implementation Prompt

```markdown
### Goal: Implement Phase 6 Virtual Machine Management
1. In `crates/kai-domain/src/machine.rs`, define `VirtualMachine` and `VirtualMachineRuntime`.
2. In `crates/kai-application/src/machines.rs`, implement `VmService`.
3. In `crates/kai-adapter-vmm`, wire communication with VMM APIs.
4. In `desktop/crates/kai-ui/src/machines_view.rs`, build VM cards and configuration modal.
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
