# Phase 12 — Kubernetes Cluster & Workload Management

**Milestone:** Native Kubernetes Control Plane, Multi-Context Switcher & Pod Management  
**Status:** `[PLANNED]`

---

## 1. Objectives & Scope
Manage local and remote Kubernetes clusters directly from Kai without requiring web dashboards. Switch kubeconfig contexts, inspect namespaces, pods, deployments, services, events, port-forward workloads, stream pod logs, and view live YAML definitions.

---

## 2. Hexagonal Architecture Specification

- **Domain (`kai-domain`)**:
  - `K8sCluster`: Entity with `name: String`, `server: String`, `context_name: String`.
  - `K8sPod`: Entity with `name: String`, `namespace: String`, `phase: PodPhase` (`Pending`, `Running`, `Succeeded`, `Failed`), `restarts: u32`, `ip: Option<String>`, `containers: Vec<String>`.
  - `K8sDeployment`: Entity with `name: String`, `namespace: String`, `replicas: (u32, u32)`.
  - `K8sService`: Entity with `name: String`, `namespace: String`, `service_type: String`, `cluster_ip: String`, `ports: Vec<String>`.
- **Ports (`kai-domain::ports`)**:
  - `KubernetesPort`:
    - `list_contexts(&self) -> Result<Vec<K8sCluster>, RuntimeError>`
    - `set_current_context(&self, name: &str) -> Result<(), RuntimeError>`
    - `list_namespaces(&self) -> Result<Vec<String>, RuntimeError>`
    - `list_pods(&self, namespace: Option<&str>) -> Result<Vec<K8sPod>, RuntimeError>`
    - `delete_pod(&self, namespace: &str, name: &str) -> Result<(), RuntimeError>`
    - `stream_pod_logs(&self, namespace: &str, name: &str, container: Option<&str>) -> Result<LogStream, RuntimeError>`
    - `port_forward(&self, namespace: &str, pod_name: &str, local_port: u16, target_port: u16) -> Result<(), RuntimeError>`
- **Application (`kai-application`)**:
  - `KubernetesService`: Manages cluster connections, context switching, workload status, and port-forward tunnels.
- **Adapters (`crates/kai-adapter-k8s`)**:
  - Native Rust Kubernetes client implementation using `kube-rs` and `k8s-openapi`.
- **Presentation (`kai-ui`)**:
  - `KubernetesView`:
    - Context switcher dropdown in header.
    - Resource navigation sidebar: Pods, Deployments, Services, ConfigMaps, Ingress.
    - Pod status table with live restart counters, age, and quick terminal/log actions.
  - `YamlEditorModal`: Formatted YAML inspector with live diff comparison.

---

## 3. Granular Tasks & Subtasks Checklist

- [ ] **3.1 Kubernetes Domain Modeling (`kai-domain::kubernetes`)**
  - [ ] Define `K8sCluster`, `K8sPod`, `K8sDeployment`, `K8sService`.
  - [ ] Define `KubernetesPort` in `kai-domain::ports`.
- [ ] **3.2 Kubernetes Adapter (`crates/kai-adapter-k8s`)**
  - [ ] Create crate `kai-adapter-k8s` utilizing `kube` and `k8s-openapi`.
  - [ ] Parse `~/.kube/config` and support switching active contexts.
  - [ ] Implement asynchronous watch streams for Pod and Event status changes.
  - [ ] Implement port-forwarding TCP proxy.
  - [ ] Add architecture test rule in `kai-testkit`.
- [ ] **3.3 Application Layer (`kai-application::kubernetes`)**
  - [ ] Implement `KubernetesService` orchestrating resource queries and background watchers.
- [ ] **3.4 GPUI Presentation Layer (`kai-ui::kubernetes`)**
  - [ ] Promote `Kubernetes` sidebar item in `model.rs` from `Planned` to `Live`.
  - [ ] Build `KubernetesView` with namespace filter and workload tabs.
  - [ ] Build Pod table with color status badges, container chips, and quick log actions.
  - [ ] Build `YamlEditorModal` displaying formatted YAML with copy button.
- [ ] **3.5 Testkit & Mock Verification**
  - [ ] Build `FakeKubernetesClient` in `kai-testkit`.
  - [ ] Unit tests for kubeconfig context resolution and pod phase mapping.

---

## 4. AI Guidance & Implementation Prompt

```markdown
### Goal: Implement Phase 12 Kubernetes Management
1. Domain:
   - In `crates/kai-domain/src/kubernetes.rs`, define K8s resources and `KubernetesPort`.
2. Adapter:
   - In `crates/kai-adapter-k8s/`, implement `KubernetesPort` via `kube-rs`.
3. Application:
   - In `crates/kai-application/src/kubernetes.rs`, implement `KubernetesService`.
4. UI:
   - In `desktop/crates/kai-ui/src/k8s_view.rs`, build context picker and pod management view.
5. Verification:
   cargo test -p kai-adapter-k8s
   cargo test --manifest-path desktop/Cargo.toml
```

---

## 5. Verification Commands
```bash
cargo test -p kai-domain --lib kubernetes
cargo test -p kai-application --lib kubernetes
cargo test -p kai-testkit --test architecture
```
