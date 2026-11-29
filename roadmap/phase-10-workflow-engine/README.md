# Phase 10 — Visual Workflow & Orchestration Engine

**Milestone:** Directed Acyclic Graph (DAG) Automation & Multi-Step Pipelines  
**Status:** `[PLANNED]`

---

## 1. Objectives & Scope
Enable users to visually create, save, execute, and monitor automated multi-step workflows. Connect triggers (webhook, cron, manual, container events), AI agents, MCP tool nodes, container lifecycle operations, conditional branches, and human approval gates into resilient execution pipelines.

---

## 2. Hexagonal Architecture Specification

- **Domain (`kai-domain`)**:
  - `Workflow`: Entity with `id: WorkflowId`, `name: String`, `nodes: Vec<WorkflowNode>`, `edges: Vec<WorkflowEdge>`.
  - `WorkflowNode`: Value object with `id: NodeId`, `kind: NodeKind` (`Trigger`, `Agent`, `McpTool`, `ContainerOp`, `Condition`, `Approval`), `config: serde_json::Value`.
  - `WorkflowRun`: Entity with `id: RunId`, `workflow_id: WorkflowId`, `status: RunStatus` (`Running`, `PausedWaitingApproval`, `Completed`, `Failed`), `step_results: BTreeMap<NodeId, StepResult>`.
- **Ports (`kai-domain::ports`)**:
  - `WorkflowEnginePort`:
    - `compile_dag(&self, workflow: &Workflow) -> Result<ExecutionPlan, RuntimeError>`
    - `execute_plan(&self, plan: ExecutionPlan) -> Result<RunId, RuntimeError>`
    - `pause_run(&self, run_id: &RunId) -> Result<(), RuntimeError>`
    - `resume_run(&self, run_id: &RunId, approval: bool) -> Result<(), RuntimeError>`
    - `cancel_run(&self, run_id: &RunId) -> Result<(), RuntimeError>`
  - `WorkflowStorePort`: Storage for workflow graphs and execution logs.
- **Application (`kai-application`)**:
  - `WorkflowService`: Manages DAG compilation, topological sorting, dependency checks, and asynchronous step evaluation.
- **Adapters (`crates/kai-workflow-engine`)**:
  - DAG executor supporting parallel branch execution (`futures::join_all`), retry policies, and timeout envelopes.
- **Presentation (`kai-ui` via Rune Framework)**:
  - `WorkflowsView`: List of workflows, status of recent runs, Create Workflow button powered by `rune-kit`.
  - `WorkflowCanvasView`: Visual node-based pipeline graph rendered directly via **`rune-mermaid`** (native GPU flowchart & state diagram renderers with zero WebView overhead) and node property inspector with `rune-edit`.
  - `WorkflowRunView`: Real-time active node highlighting, spring transitions (`rune-motion`), and live step output stream.

---

## 3. Granular Tasks & Subtasks Checklist

- [ ] **3.1 Workflow Domain Modeling (`kai-domain::workflow`)**
  - [ ] Define `Workflow`, `WorkflowNode`, `WorkflowEdge`.
  - [ ] Implement cycle detection algorithm (Kahn's topological sort) rejecting invalid graphs with cycles.
  - [ ] Define `WorkflowEnginePort` and `WorkflowStorePort` in `kai-domain::ports`.
- [ ] **3.2 Execution Engine (`crates/kai-workflow-engine`)**
  - [ ] Create crate `kai-workflow-engine` implementing `WorkflowEnginePort`.
  - [ ] Implement node runners:
    - [ ] `ContainerOpRunner`: Starts, stops, or creates containers.
    - [ ] `McpToolRunner`: Dispatches tool calls to connected MCP servers.
    - [ ] `AgentRunner`: Executes system prompts and returns structured conclusions.
    - [ ] `ConditionRunner`: Evaluates JSONPath comparisons (`equals`, `contains`, `greater_than`).
    - [ ] `ApprovalRunner`: Halts execution until user confirms via UI.
  - [ ] Add architecture test rule in `kai-testkit`.
- [ ] **3.3 Application Layer (`kai-application::workflows`)**
  - [ ] Implement `WorkflowService` handling run lifecycles, checkpoints, and failure recovery.
- [ ] **3.4 Rune Presentation Layer (`kai-ui::workflows`)**
  - [ ] Promote `Workflows` sidebar item in `model.rs` from `Planned` to `Live`.
  - [ ] Build `WorkflowsView` with run history table using `rune-kit` virtualized rows.
  - [ ] Render visual DAG pipeline graphs using `rune-mermaid`.
  - [ ] Build live run visualizer with active node pulses via `rune-motion` springs.
- [ ] **3.5 Testkit & Verification**
  - [ ] Unit tests for parallel branch joins and step failure handling.

---

## 4. AI Guidance & Implementation Prompt

```markdown
### Goal: Implement Phase 10 Visual Workflow Engine
1. Domain:
   - In `crates/kai-domain/src/workflow.rs`, define DAG graph structs and cycle detection.
2. Engine:
   - In `crates/kai-workflow-engine/`, build topological step executor.
3. UI:
   - In `desktop/crates/kai-ui/src/workflows_view.rs`, build node editor canvas.
4. Verification:
   cargo test -p kai-workflow-engine
   cargo test --manifest-path desktop/Cargo.toml
```

---

## 5. Verification Commands
```bash
cargo test -p kai-domain --lib workflow
cargo test -p kai-application --lib workflows
cargo test -p kai-testkit --test architecture
```
