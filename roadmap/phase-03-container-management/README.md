# Phase 03 — Container Management (Deep Lifecycle, Inspection & Diagnostics)

**Milestone:** Production-Grade Container Lifecycle, Health Diagnostics, Sysctl Tuning & Port Management  
**Status:** `[IN PROGRESS]` (Core Lifecycle Done · Deep Inspection, Creation & Diagnostics In-Progress)

---

## 1. Deep Research: Real-World Docker & Container Pain Points Solved by Kai

Through analysis of the top reported issues on [docker/for-mac](https://github.com/docker/for-mac/issues), [docker-library/redis](https://github.com/docker-library/redis/issues), and developer community discussions:

### Pain Point 1: Redis Kernel Parameter Warnings & Write Stalls
- **The Issue**: Every developer running `redis:alpine` or `redis:latest` encounters three severe startup warnings:
  1. `WARNING: The TCP backlog setting of 511 cannot be enforced because /proc/sys/net/core/somaxconn is set to the lower value of 128.`
  2. `WARNING overcommit_memory is set to 0! Background save may fail under low memory condition.`
  3. `WARNING you have Transparent Huge Pages (THP) support enabled in your kernel. This will create latency and memory usage issues with Redis.`
  - When memory runs tight, Redis background snapshot (`BGSAVE`) fails with `Can't save in background: fork: Cannot allocate memory` because Linux default `vm.overcommit_memory=0` rejects the copy-on-write fork.
- **How Kai & Kiri Resolve This**:
  - Kiri's guest Linux microVM kernel is configured with `vm.overcommit_memory = 1`, `net.core.somaxconn = 1024`, and THP disabled by default for container namespaces.
  - Kai's Container Creation & Inspection dialog surfaces sysctl tuning profiles (`--sysctl net.core.somaxconn=511`, `vm.overcommit_memory=1`) with one-click presets for Redis, PostgreSQL, and Elasticsearch.

### Pain Point 2: Silent OOMKilled Containers (Exit Code 137)
- **The Issue**: Developers wake up to dead containers or broken databases without understanding why. Docker Desktop reports `Exited (137)`, leaving developers to guess that 137 = 128 + 9 (SIGKILL from Linux Kernel cgroup Out-Of-Memory Killer).
- **How Kai & Kiri Resolve This**:
  - Kai inspects the container exit status: when `ExitCode == 137` or `OOMKilled == true`, Kai immediately tags the container with a clear red badge: **`OOMKilled (Out of Memory)`**.
  - Displays maximum memory reached vs assigned limit and suggests increasing memory allocation.

### Pain Point 3: Port Conflict Hell (`address already in use`)
- **The Issue**: Running a container fails with `bind: address already in use` without identifying *which* process on macOS or in other containers is holding port 8080, 5432, or 6379.
- **How Kai & Kiri Resolve This**:
  - Kai detects port conflicts prior to container launch using host socket checks (`lsof -i :<port>`).
  - If occupied, Kai shows a modal: *"Port 8080 is held by PID 14210 (Node.js)"* with an option to remap to the next available port (e.g. 8081) or terminate the conflicting process.

### Pain Point 4: Zombie PID 1 & Signal Trapping
- **The Issue**: Containers running scripts or Node.js as PID 1 do not forward `SIGTERM`, causing `docker stop` to hang for 10 seconds before forcefully sending `SIGKILL`, corrupting databases.
- **How Kai & Kiri Resolve This**:
  - Kiri includes a built-in lightweight init process (`tini` style init) enabled by default for all managed containers.
  - Kai surfaces graceful shutdown countdowns with interactive "Force Kill Now" buttons.

---

## 2. Hexagonal Architecture Specification

- **Domain (`kai-domain::container`)**:
  - `Container`: Core entity with `id`, `name`, `image`, `state`, `status`, `ports`, `created_unix`.
  - `ContainerDetails`: Detailed inspection aggregate:
    - `env_vars: Vec<(String, String)>`
    - `mounts: Vec<ContainerMount>` (host_path, container_path, mode, propagation)
    - `network_settings: ContainerNetworkInfo` (IP, MAC, Gateway, Bridge, exposed ports)
    - `cgroup_limits: ResourceLimits` (memory_limit_bytes, cpu_quota, cpu_period)
    - `health_status: Option<HealthCheckStatus>` (Healthy, Unhealthy, Starting)
    - `exit_analysis: Option<ExitAnalysis>` (OOMKilled, Segfault, Clean, Error)
    - `sysctls: BTreeMap<String, String>`
    - `raw_json: String`
  - `PortConflict`: Value object with `port: u16`, `conflicting_process: Option<String>`.
- **Ports (`kai-domain::ports`)**:
  - `ContainerRuntime` additions:
    - `inspect_container(id: &ContainerId) -> Result<ContainerDetails, RuntimeError>`
    - `create_container(req: ContainerCreateRequest) -> Result<ContainerId, RuntimeError>`
    - `stream_container_logs(id: &ContainerId, stdout: bool, stderr: bool, tail: usize) -> Result<Box<dyn Stream<Item = LogLine>>, RuntimeError>`
    - `stream_container_stats(id: &ContainerId) -> Result<Box<dyn Stream<Item = ContainerStats>>, RuntimeError>`
    - `check_port_conflicts(ports: &[u16]) -> Result<Vec<PortConflict>, RuntimeError>`
- **Application (`kai-application::containers`)**:
  - Use Cases:
    - `InspectContainer`: Fetches and parses full container configuration with OOM / error diagnosis.
    - `CreateContainerWithTuning`: Validates port conflicts and applies sysctl optimization presets.
    - `StreamContainerLogs`: Handles demuxed streaming logs with backpressure.
    - `StreamContainerStats`: Real-time CPU, RAM, network RX/TX bandwidth computation.
- **Adapters (`kai-adapter-kiri`)**:
  - Engine HTTP REST calls:
    - `GET /containers/{id}/json` (Inspect)
    - `POST /containers/create` (Create with sysctls, mounts, env, resource limits)
    - `GET /containers/{id}/logs?stdout=true&stderr=true&follow=true`
    - `GET /containers/{id}/stats?stream=true`
- **Presentation (`kai-ui`)**:
  - `ContainersView`: Responsive table with search, status filters, bulk selection, lifecycle buttons.
  - `ContainerDetailView`: Tabbed sub-view:
    - `Overview & Diagnostics`: Health status, OOM detection banner, uptime, IP.
    - `Environment`: Key-value manager with hide/reveal secret toggle and search filter.
    - `Mounts & Storage`: Bind mounts vs named volume explorer.
    - `Port Mappings`: Host-to-container port table with quick localhost link button.
    - `Raw JSON`: Fast, syntax-colored JSON inspector with "Copy JSON".
  - `CreateContainerModal`:
    - Image selection with registry search suggestion.
    - Port allocation with real-time conflict checking.
    - Workload optimization presets: Redis (sysctl overcommit), PostgreSQL (fsync safe), Node.js (PID 1 init).

---

## 3. Granular Tasks & Subtasks Checklist

- [x] **3.1 Core Container Lifecycle**
  - [x] Responsive table listing all containers with reactive state updates.
  - [x] Lifecycle action buttons: `Start`, `Stop`, `Restart`, `Pause`, `Resume`.
  - [x] In-place destructive action confirmation ("Confirm remove" / "Cancel").
  - [x] Toggle filter for stopped containers (`⌘⇧A`).
  - [x] Real-time engine event polling and change streaming.
- [x] **3.2 Deep Container Inspection (`kai-domain`, `kai-application`, `kai-ui`)**
  - [x] Define `ContainerDetails`, `ContainerMount`, and `ExitDiagnostics` in `kai-domain::container`.
  - [x] Add `inspect_container` method to `ContainerRuntime` port in `kai-domain::ports`.
  - [x] Implement `InspectContainer` use case in `kai-application::containers`.
  - [x] Implement `GET /containers/{id}/json` parser in `kai-adapter-kiri`.
  - [x] Build `ContainerDetailView` in `kai-ui`:
    - [x] Diagnostics banner detecting Exit 137 (OOMKilled) with recovery guidance.
    - [x] `Overview` tab: Working dir, command, entrypoint, restart policy, IP.
    - [x] `Environment` tab: Key-value table with search, copy, and secret masking.
    - [x] `Mounts & Volumes` tab: Host path, container destination, read/write permissions.
    - [x] `Port Mappings` tab: Port bindings with clickable `http://localhost:<port>` links.
    - [x] `Raw JSON` tab: JSON tree viewer with instant clipboard copy.
  - [x] Wire clicking container name in container table to navigate to `ContainerDetailView`.
- [x] **3.3 Production Container Creation Dialog (`kai-ui`)**
  - [x] Define `ContainerCreateRequest` in `kai-domain` with sysctls, env, ports, mounts.
  - [x] Implement `create_container` in `ContainerRuntime` and `kai-adapter-kiri`.
  - [x] Build `CreateContainerModal`:
    - [x] Image name input.
    - [x] Host:Container port mapping inputs.
    - [x] Environment variable key:value editor.
    - [x] One-click Tuning Presets:
      - [x] **Redis**: `--sysctl vm.overcommit_memory=1 --sysctl net.core.somaxconn=511`
      - [x] **Node/Python**: Init process flag (`--init`) to eliminate zombie PIDs.
  - [x] Add `+ New Container` button to header bar in Containers view.
- [ ] **3.4 Live Logs Streaming Viewer (`kai-ui::logs`)**
  - [ ] Implement demuxed stdout/stderr log stream in `kai-adapter-kiri`.
  - [ ] Virtualized scrollable log console with search filter and timestamp toggle.
  - [ ] Auto-scroll lock toggle (scrolls to bottom on new lines unless user scrolls up).
- [ ] **3.5 Real-Time Container Stats Meter**
  - [ ] Implement `GET /containers/{id}/stats?stream=true` streaming parser.
  - [ ] Real-time CPU% gauge and RAM usage dial in the container detail header.
- [x] **3.6 Testkit & Automated Verification**
  - [x] Implement `inspect_container` and `create_container` in `FakeRuntime` in `kai-testkit`.
  - [x] Headless GPUI test `container_detail_inspection_and_tabs_render` verifying navigation and tab switching.
  - [x] Headless GPUI test `create_container_modal_opens_and_submits` verifying container launch.

---

## 4. AI Guidance & Implementation Prompt

```markdown
### Goal: Implement Container Inspection Detail View & Diagnostics (Phase 3)
Work across `crates/kai-domain`, `crates/kai-application`, `crates/kai-adapter-kiri`, and `desktop/crates/kai-ui`.

Requirements:
1. Domain:
   - In `crates/kai-domain/src/container.rs`, define `ContainerDetails` with:
     `env: Vec<(String, String)>`, `mounts: Vec<MountInfo>`, `exit_analysis: Option<ExitAnalysis>`,
     `ports: Vec<PortMapping>`, `raw_json: String`.
   - Implement `ExitAnalysis::from_exit_code(code: i64, oom_killed: bool)` detecting OOMKilled (Exit 137).
   - Add `fn inspect_container(&self, id: &ContainerId) -> Result<ContainerDetails, RuntimeError>` to `ContainerRuntime` in `ports.rs`.
2. Application:
   - Implement `InspectContainer` use case in `crates/kai-application/src/containers.rs`.
3. Adapter:
   - In `crates/kai-adapter-kiri/src/lib.rs`, call `GET /containers/{id}/json` and deserialize container inspection JSON.
4. UI:
   - Create `desktop/crates/kai-ui/src/container_detail.rs`.
   - Render tabbed navigation: [Overview & Diagnostics], [Environment], [Mounts], [Ports], [Raw JSON].
   - If OOMKilled is detected, display a prominent red alert banner explaining Exit 137.
   - Wire row click on container in `shell.rs` to open `ContainerDetailView`.
5. Tests & Verification:
   cargo test -p kai-domain --lib container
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
