# Phase 08 — AI Workspace: Models, Providers & Agents

**Milestone:** Native LLM Hub, Token Analytics, Streaming Sessions & Safety Gates  
**Status:** `[PLANNED]`

---

## 1. Deep Research: Real-World Developer Pain Points in AI Tooling Solved by Kai

From developer workflows building with Claude, OpenAI, Ollama, and LangChain:

### Pain Point 1: Plain-Text API Key Leaks in `.env` and Git
- **The Issue**: Developers frequently put `ANTHROPIC_API_KEY` and `OPENAI_API_KEY` into local `.env` files or Docker Compose YAML files, risking accidental git commits and compromised keys.
- **How Kai & Kiri Resolve This**:
  - Kai integrates Apple's native **macOS Keychain Services** (`Security.framework`).
  - API keys are entered once into Kai's secure credential vault and resolved in-memory when making API calls. No keys are ever written to unencrypted configuration files on disk.

### Pain Point 2: Runaway Agent Loops & Uncontrolled Destructive Execution
- **The Issue**: Autonomous AI agents given tool execution capabilities can enter endless loops or execute destructive operations (e.g. deleting containers, wiping databases, removing source directories) without developer awareness.
- **How Kai & Kiri Resolve This**:
  - Kai implements an **Autonomous Action Safety Gate**: all tools registered with agents are tagged with an authorization policy (`Read-Only / Safe` vs `Destructive / Write`).
  - Destructive tools (stopping production databases, removing containers, pruning volumes) automatically pause execution and trigger a native GPUI modal: *"Agent 'DeployBot' requested to delete container 'postgres'. Approve or Reject?"*

### Pain Point 3: Token Usage Blindness & Runaway Costs
- **The Issue**: Developers running agentic workflows lose track of context window explosion and spend hundreds of dollars on repetitive API calls without visual telemetry.
- **How Kai & Kiri Resolve This**:
  - Kai tracks **exact token consumption** per turn (prompt tokens, completion tokens, cached prompt read/write tokens) and displays live cost estimates in the chat header.

### Pain Point 4: Slow CPU-Only Local LLM Inference Inside Containers
- **The Issue**: Running local models (Ollama / Llama.cpp) inside standard container VMs fails to leverage Apple Silicon unified memory and Metal GPU cores, resulting in sluggish 2–4 tokens/sec inference.
- **How Kai & Kiri Resolve This**:
  - Kai provides a native host-side Ollama/Llama adapter that connects directly to macOS Metal-accelerated inference endpoints, achieving 60–100+ tokens/sec on Apple Silicon while orchestrating containers over Kiri.

---

## 2. Hexagonal Architecture Specification

- **Domain (`kai-domain::agent`)**:
  - `Agent`: Aggregate with `id: AgentId`, `name: String`, `model_id: ModelId`, `system_prompt: String`, `temperature: f32`, `tool_policy: ToolPolicy`.
  - `ModelProvider`: Value object with `provider_type` (`Anthropic`, `OpenAI`, `Ollama`), `key_ref: KeychainRef`, `base_url: Option<String>`.
  - `AgentSession`: Aggregate with `id: SessionId`, `agent_id: AgentId`, `turns: Vec<ConversationTurn>`, `token_metrics: SessionTokenMetrics`.
  - `ConversationTurn`: Value object with user prompt, assistant response chunks, tool invocations, and execution statuses.
  - `ToolExecutionRequest`: Entity with `tool_id`, `arguments`, `is_destructive: bool`, `approval_status: ApprovalStatus`.
- **Ports (`kai-domain::ports`)**:
  - `LlmProviderPort`:
    - `stream_chat(&self, model: &str, messages: &[Message], tools: &[ToolDefinition]) -> Result<Box<dyn Stream<Item = StreamChunk>>, RuntimeError>`
  - `AgentRepository`:
    - `save_agent(&self, agent: &Agent) -> Result<(), RuntimeError>`
    - `get_agent(&self, id: &AgentId) -> Result<Option<Agent>, RuntimeError>`
    - `list_agents(&self) -> Result<Vec<Agent>, RuntimeError>`
    - `save_session(&self, session: &AgentSession) -> Result<(), RuntimeError>`
    - `load_session(&self, id: &SessionId) -> Result<Option<AgentSession>, RuntimeError>`
- **Application (`kai-application::agents`)**:
  - `AgentService`: Manages agent configuration, tool authorization gates, and multi-turn conversation turn-taking.
- **Adapters (`crates/kai-adapter-llm`, `crates/kai-adapter-sqlite`)**:
  - Anthropic Messages API client with SSE streaming (`content_block_delta`, `tool_use`).
  - OpenAI Chat Completions SSE client.
  - Local Ollama streaming client.
  - SQLite persistence adapter for conversation histories and memory.
- **Presentation (`kai-ui`)**:
  - `AgentsView`: Grid of agents, assigned model badges, active session counters, Create Agent modal.
  - `AgentChatView`: Real-time streaming response blocks, collapsible tool-call inspection cards, token usage counter.
  - `ModelsView`: Provider configuration, Keychain API key status, default model selector.
  - `ToolApprovalModal`: Human-in-the-loop security modal for destructive actions.

---

## 3. Granular Tasks & Subtasks Checklist

- [ ] **3.1 Domain Modeling (`kai-domain::agent`)**
  - [ ] Define `Agent`, `AgentId`, `ModelId`, `AgentConfig`.
  - [ ] Define `AgentSession`, `SessionId`, `ConversationTurn`, `SessionTokenMetrics`.
  - [ ] Define `ToolPolicy` and `ToolExecutionRequest`.
  - [ ] Define `LlmProviderPort` and `AgentRepository` in `kai-domain::ports`.
- [ ] **3.2 LLM Streaming Adapter (`crates/kai-adapter-llm`)**
  - [ ] Create crate `kai-adapter-llm` implementing `LlmProviderPort`.
  - [ ] Implement Anthropic Claude Messages API SSE client with chunk parsing.
  - [ ] Implement OpenAI Chat Completions SSE client.
  - [ ] Implement local Ollama streaming client connecting to host Metal runner.
  - [ ] Add architecture test rule in `kai-testkit` classifying `kai-adapter-llm`.
- [ ] **3.3 Secure Persistence (`crates/kai-adapter-sqlite`)**
  - [ ] Create crate `kai-adapter-sqlite` implementing `AgentRepository`.
  - [ ] Schema migrations for `agents`, `sessions`, `turns`.
  - [ ] Verify zero plain-text secrets are stored in SQLite tables (store only Keychain references).
- [ ] **3.4 Application Layer (`kai-application::agents`)**
  - [ ] Implement `AgentExecutionService` managing conversation turns and tool execution cycles.
  - [ ] Implement Human-In-The-Loop approval gate for tools tagged `is_destructive`.
  - [ ] Track prompt tokens, completion tokens, and prompt caching read/write counts.
- [ ] **3.5 GPUI Presentation Layer (`kai-ui::agents`)**
  - [ ] Promote `Agents`, `Agent Sessions`, and `Models` sidebar items to `Live`.
  - [ ] Build `AgentsView` with Create Agent modal (system instructions, model dropdown, tool toggles).
  - [ ] Build `AgentChatView` with real-time streaming tokens and Markdown rendering.
  - [ ] Build interactive tool execution cards displaying arguments, status, and output.
  - [ ] Build `ToolApprovalModal` prompting user for approval when an agent triggers destructive actions.
- [ ] **3.6 Testkit & Fakes**
  - [ ] Implement `FakeLlmProvider` producing deterministic scripted streaming tokens in `kai-testkit`.
  - [ ] Unit tests for multi-turn conversational history persistence and approval gate halting.

---

## 4. AI Guidance & Implementation Prompt

```markdown
### Goal: Implement Phase 8 AI Workspace Models and Agents
Work across `crates/kai-domain`, `crates/kai-application`, `crates/kai-adapter-llm`, and `desktop/crates/kai-ui`.

Requirements:
1. Domain:
   - In `crates/kai-domain/src/agent.rs`, define `Agent`, `AgentSession`, `ConversationTurn`, `LlmProviderPort`.
2. Application:
   - In `crates/kai-application/src/agents.rs`, implement `AgentExecutionService`.
   - Halt execution and emit `ApprovalNeeded` whenever a tool with `is_destructive: true` is invoked.
3. Adapter:
   - In `crates/kai-adapter-llm/`, implement Anthropic SSE streaming client.
4. UI:
   - In `desktop/crates/kai-ui/src/agent_chat.rs`, build streaming conversation view with tool cards.
   - Update `model.rs` so Sections are Live.
5. Verification:
   cargo test -p kai-application --lib agents
   cargo test --manifest-path desktop/Cargo.toml
```

---

## 5. Verification Commands
```bash
cargo test -p kai-domain --lib agent
cargo test -p kai-application --lib agents
cargo test -p kai-testkit --test architecture
```
