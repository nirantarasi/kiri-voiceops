# Kai Desktop — Comprehensive Engineering Roadmap & Task Hub

> **Rust-First · Strict Hexagonal Architecture · Native macOS · GPUI**  
> A unified developer platform combining infrastructure orchestration, native terminal & tools, AI workspace with MCP, and full-stack observability.

---

## Workspace Progress Matrix

| Phase | Milestone Name | Category | Status | Target Crate / Modules |
| :---: | :--- | :--- | :---: | :--- |
| **00** | [Architecture & Repository Foundation](phase-00-architecture-foundation/README.md) | Core | `[COMPLETED]` | `kai-domain`, `kai-application`, `kai-testkit` |
| **01** | [GPUI Foundation & Design System](phase-01-gpui-design-system/README.md) | Presentation | `[COMPLETED]` | `kai-ui::components`, `kai-desktop` |
| **02** | [Overview Dashboard & Global Navigation](phase-02-overview-dashboard-navigation/README.md) | Core | `[COMPLETED]` | `kai-ui::overview`, `command_palette` |
| **03** | [Container Management (Deep Lifecycle & Inspection)](phase-03-container-management/README.md) | Infrastructure | `[IN PROGRESS]` | `kai-domain::container`, `kai-adapter-kiri` |
| **04** | [Image Management & Registry Integration](phase-04-image-management/README.md) | Infrastructure | `[PLANNED]` | `kai-domain::image`, `kai-adapter-kiri` |
| **05** | [Storage (Volumes) & Network Management](phase-05-volumes-networks/README.md) | Infrastructure | `[PLANNED]` | `kai-domain::volume`, `kai-domain::network` |
| **06** | [Virtual Machines & Virtualization](phase-06-virtual-machines/README.md) | Infrastructure | `[PLANNED]` | `kai-domain::machine`, `kai-adapter-vmm` |
| **07** | [Developer Tools: Embedded Terminal & Logs](phase-07-terminal-logs/README.md) | Dev Tools | `[PLANNED]` | `kai-domain::terminal`, `kai-domain::logs` |
| **08** | [AI Workspace: Models, Providers & Agents](phase-08-ai-models-agents/README.md) | AI Workspace | `[PLANNED]` | `kai-domain::agent`, `kai-adapter-llm` |
| **09** | [Model Context Protocol (MCP) Server Hub](phase-09-mcp-server-management/README.md) | AI Workspace | `[PLANNED]` | `kai-domain::mcp`, `kai-adapter-mcp` |
| **10** | [Visual Workflow & Orchestration Engine](phase-10-workflow-engine/README.md) | AI Workspace | `[PLANNED]` | `kai-domain::workflow`, `kai-workflow` |
| **11** | [Observability Platform: Metrics, Logs & Traces](phase-11-observability-platform/README.md) | Observability | `[PLANNED]` | `kai-domain::observability`, `kai-adapter-otel` |
| **12** | [Kubernetes Cluster & Workload Management](phase-12-kubernetes-management/README.md) | Infrastructure | `[PLANNED]` | `kai-domain::kubernetes`, `kai-adapter-k8s` |
| **13** | [Platform Security, Keychain & Isolation](phase-13-security-permissions/README.md) | System | `[PLANNED]` | `kai-domain::security`, `kai-adapter-keychain` |
| **14** | [Extension Ecosystem & Plugin Runtime](phase-14-extension-ecosystem/README.md) | System | `[PLANNED]` | `kai-domain::extension`, `kai-extensions` |
| **15** | [Application Preferences & Diagnostics](phase-15-settings-diagnostics/README.md) | System | `[PLANNED]` | `kai-domain::settings`, `kai-ui::settings` |
| **16** | [Production Hardening, Signing & Distribution](phase-16-production-release/README.md) | Release | `[PLANNED]` | `xtask`, `packaging`, `.github/workflows` |

---

## Directory Navigation

Each phase folder contains:
1. **Architectural Specification**: Hexagonal mappings for Domain, Ports, Application, Adapters, and UI.
2. **Granular Tasks & Subtasks Checklist**: Deep-dive items to ensure zero omissions during implementation.
3. **AI Guidance & Implementation Prompt**: Ready-to-execute prompt for autonomous coding agents.
4. **Acceptance Criteria & Verification Commands**: Test suites and verification commands.
