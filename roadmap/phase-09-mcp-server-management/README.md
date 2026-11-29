# Phase 09 — Model Context Protocol (MCP) Server Management

**Milestone:** First-Class MCP Client, STDIO/HTTP Transports & Tool Security  
**Status:** `[PLANNED]`

---

## 1. Objectives & Scope
Integrate Model Context Protocol (MCP) as a first-class citizen in Kai. Enable registering, managing, and connecting to MCP servers over STDIO (child processes) and Streamable HTTP (SSE). Discover server tools, resources, and prompts, enforce granular user permissions, and expose approved tools to AI agents.

---

## 2. Hexagonal Architecture Specification

- **Domain (`kai-domain`)**:
  - `McpServer`: Entity with `id: McpServerId`, `name: String`, `transport: McpTransportType` (`Stdio`, `HttpSse`), `command: String`, `args: Vec<String>`, `env: Vec<(String, String)>`, `status: McpStatus`.
  - `McpTool`: Value object with `name: String`, `description: String`, `input_schema: serde_json::Value`.
  - `McpResource`, `McpPrompt`: Domain representations of server capabilities.
  - `ToolExecutionRequest`: Entity with `agent_id`, `tool_name`, `arguments`, `approval_status`.
- **Ports (`kai-domain::ports`)**:
  - `McpClientPort`:
    - `connect(&self, server: &McpServer) -> Result<McpConnectionHandle, RuntimeError>`
    - `list_tools(&self, handle: &McpConnectionHandle) -> Result<Vec<McpTool>, RuntimeError>`
    - `call_tool(&self, handle: &McpConnectionHandle, name: &str, args: serde_json::Value) -> Result<serde_json::Value, RuntimeError>`
    - `disconnect(&self, handle: &McpConnectionHandle) -> Result<(), RuntimeError>`
  - `McpRegistryStore`:
    - `save_server(&self, server: &McpServer) -> Result<(), RuntimeError>`
    - `list_servers(&self) -> Result<Vec<McpServer>, RuntimeError>`
- **Application (`kai-application`)**:
  - `McpService`: Manages server discovery, process supervisors, connection health heartbeats, and tool dispatch gates.
- **Adapters (`crates/kai-adapter-mcp`)**:
  - STDIO client spawning child processes and framing JSON-RPC 2.0 messages over stdin/stdout.
  - HTTP client connecting to SSE endpoint and posting JSON-RPC requests.
- **Presentation (`kai-ui`)**:
  - `McpServersView`: Grid of servers, green connection status pills, latency gauge, discovered tools counter.
  - `McpToolExplorer`: Interactive parameter schema inspector and test runner.
  - `ToolApprovalModal`: Security prompt asking user approval before executing sensitive tool actions.

---

## 3. Granular Tasks & Subtasks Checklist

- [ ] **3.1 MCP Domain Modeling (`kai-domain::mcp`)**
  - [ ] Define `McpServer`, `McpServerId`, `McpStatus`.
  - [ ] Define `McpTool` and `ToolSchema`.
  - [ ] Define `McpClientPort` and `McpRegistryStore` in `kai-domain::ports`.
- [ ] **3.2 MCP Client Transport Adapter (`crates/kai-adapter-mcp`)**
  - [ ] Create crate `kai-adapter-mcp` implementing JSON-RPC 2.0 protocol codec.
  - [ ] Implement STDIO client: Child process spawning, pipe redirection, exit code monitoring, zombie reaping.
  - [ ] Implement Streamable HTTP client (SSE connection + POST requests).
  - [ ] Implement server capability discovery (`initialize`, `tools/list`, `resources/list`).
  - [ ] Add architecture test rule in `kai-testkit` classifying `kai-adapter-mcp`.
- [ ] **3.3 Application Layer (`kai-application::mcp`)**
  - [ ] Implement `McpService` managing connection pools and auto-reconnection on failure.
  - [ ] Enforce user authorization gate for destructive tool invocations.
- [ ] **3.4 GPUI Presentation Layer (`kai-ui::mcp`)**
  - [ ] Promote `MCP Servers` and `Tools` sidebar items in `model.rs` from `Planned` to `Live`.
  - [ ] Build `McpServersView` with "Add Server" modal (Command, arguments, environment variables).
  - [ ] Build interactive `ToolExplorer` showing JSON parameter schema and test execute button.
  - [ ] Build `ToolApprovalModal` for human-in-the-loop agent approvals.
- [ ] **3.5 Testkit & Mock Verification**
  - [ ] Implement `FakeMcpServer` in `kai-testkit`.
  - [ ] Unit tests verifying JSON-RPC 2.0 error handling and timeout recovery.

---

## 4. AI Guidance & Implementation Prompt

```markdown
### Goal: Implement Phase 9 MCP Server Management
1. Domain:
   - In `crates/kai-domain/src/mcp.rs`, define `McpServer`, `McpTool`, `McpClientPort`.
2. Adapter:
   - In `crates/kai-adapter-mcp/`, build STDIO JSON-RPC 2.0 transport client.
3. Application:
   - In `crates/kai-application/src/mcp.rs`, implement `McpService`.
4. UI:
   - In `desktop/crates/kai-ui/src/mcp_view.rs`, build server management view and tool testing modal.
5. Verification:
   cargo test -p kai-adapter-mcp
   cargo test --manifest-path desktop/Cargo.toml
```

---

## 5. Verification Commands
```bash
cargo test -p kai-domain --lib mcp
cargo test -p kai-application --lib mcp
cargo test -p kai-testkit --test architecture
```
