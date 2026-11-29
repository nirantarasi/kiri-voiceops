# Phase 08 — AI Workspace: Models, Providers & Agents

**Milestone:** Native LLM Provider Hub, Agent Runtime & Streaming Sessions  
**Status:** `[PLANNED]`

---

## 1. Objectives & Scope
Transform Kai into a native AI agent workstation. Manage LLM providers (Anthropic Claude, OpenAI, local Ollama / Llama.cpp), model parameters, system prompts, tool assignments, agent sessions, token usage analytics, and streaming responses with tool-call inspection.

---

## 2. Hexagonal Architecture Specification

- **Domain (`kai-domain`)**:
  - `Agent`: Entity with `id: AgentId`, `name: String`, `model_id: ModelId`, `system_prompt: String`, `temperature: f32`, `tools: Vec<ToolId>`.
  - `ModelProvider`: Value object with `provider_type` (Anthropic, OpenAI, Ollama), `api_key_ref`, `base_url`.
  - `AgentSession`: Entity with `id: SessionId`, `agent_id: AgentId`, `messages: Vec<Message>`, `token_usage: TokenUsage`.
  - `Message`: Value object with role (`User`, `Assistant`, `ToolCall`, `ToolResult`), content, and timestamp.
- **Ports (`kai-domain::ports`)**:
  - `LlmProviderPort`:
    - `stream_chat(&self, model: &str, messages: &[Message], tools: &[ToolSchema]) -> Result<Box<dyn Stream<Item = StreamChunk>>, RuntimeError>`
  - `AgentRepository`:
    - `save_agent(&self, agent: &Agent) -> Result<(), RuntimeError>`
    - `get_agent(&self, id: &AgentId) -> Result<Option<Agent>, RuntimeError>`
    - `list_agents(&self) -> Result<Vec<Agent>, RuntimeError>`
    - `save_session(&self, session: &AgentSession) -> Result<(), RuntimeError>`
    - `load_session(&self, id: &SessionId) -> Result<Option<AgentSession>, RuntimeError>`
- **Application (`kai-application`)**:
  - `AgentService`: Manages agent definitions, session persistence, and turn-taking orchestration between prompt, LLM streaming, and tool execution.
- **Adapters (`kai-adapter-llm`, `kai-adapter-sqlite`)**:
  - `crates/kai-adapter-llm`: Anthropic SSE client (Claude Messages API) and OpenAI client.
  - `crates/kai-adapter-sqlite`: Local conversation history and agent database.
- **Presentation (`kai-ui`)**:
  - `AgentsView`: Grid of configured agents, model badges, active session counts.
  - `AgentChatView`: Real-time streaming response blocks, collapsible tool-call inspection cards, token usage counter.
  - `ModelsView`: Provider configuration, API key setup, default model selector.

---

## 3. Granular Tasks & Subtasks Checklist

- [ ] **3.1 Domain Modeling (`kai-domain::agent`)**
  - [ ] Define `Agent`, `AgentId`, `AgentConfig`.
  - [ ] Define `AgentSession`, `SessionId`, `Message`, `TokenUsage`.
  - [ ] Define `LlmProviderPort` and `AgentRepository` in `kai-domain::ports`.
- [ ] **3.2 LLM Adapter Layer (`crates/kai-adapter-llm`)**
  - [ ] Create crate `kai-adapter-llm` implementing `LlmProviderPort`.
  - [ ] Implement Anthropic Claude Messages API SSE streaming parser (`content_block_delta`, `tool_use`).
  - [ ] Implement OpenAI Chat Completions streaming parser.
  - [ ] Implement local Ollama streaming client.
  - [ ] Add architecture test rule in `kai-testkit` classifying `kai-adapter-llm`.
- [ ] **3.3 Persistence Adapter (`crates/kai-adapter-sqlite`)**
  - [ ] Create crate `kai-adapter-sqlite` implementing `AgentRepository`.
  - [ ] SQLite schema migrations for `agents`, `sessions`, `messages`.
- [ ] **3.4 Application Layer (`kai-application::agents`)**
  - [ ] Implement `AgentExecutionService` managing multi-turn conversations and tool dispatch loops.
  - [ ] Track input, output, and cumulative token consumption per session.
- [ ] **3.5 GPUI Presentation Layer (`kai-ui::agents`)**
  - [ ] Promote `Agents`, `Agent Sessions`, and `Models` sidebar items to `Live`.
  - [ ] Build `AgentsView` with Create Agent modal (system instructions, model dropdown, tool toggles).
  - [ ] Build `AgentChatView` with real-time token streaming and Markdown rendering.
  - [ ] Build interactive tool execution cards displaying arguments, status, and output.
- [ ] **3.6 Testkit & Fakes**
  - [ ] Implement `FakeLlmProvider` producing deterministic scripted streaming tokens in `kai-testkit`.
  - [ ] Unit tests for multi-turn conversational history persistence.

---

## 4. AI Guidance & Implementation Prompt

```markdown
### Goal: Implement Phase 8 AI Workspace Models and Agents
1. Domain:
   - In `crates/kai-domain/src/agent.rs`, define `Agent`, `AgentSession`, `Message`, `LlmProviderPort`.
2. Application:
   - In `crates/kai-application/src/agents.rs`, implement `AgentExecutionService`.
3. Adapter:
   - In `crates/kai-adapter-llm/`, implement Anthropic SSE streaming client.
4. UI:
   - In `desktop/crates/kai-ui/src/agent_chat.rs`, build streaming conversation view with tool cards.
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
