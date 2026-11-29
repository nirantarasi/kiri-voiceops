# Phase 11 — Observability Platform: Metrics, Logs & Traces

**Milestone:** Full-Stack Monitoring, Prometheus Timeseries & OpenTelemetry (OTLP) Tracing  
**Status:** `[PLANNED]`

---

## 1. Objectives & Scope
Build a comprehensive Grafana-style observability platform directly inside Kai. Collect, visualize, and correlate Prometheus-compatible metrics, structured container logs, and OpenTelemetry (OTLP) distributed traces across containers, virtual machines, and AI agent executions.

---

## 2. Hexagonal Architecture Specification

- **Domain (`kai-domain`)**:
  - `MetricSeries`: Entity with `metric_name: String`, `labels: BTreeMap<String, String>`, `points: Vec<(SystemTime, f64)>`.
  - `TraceSpan`: Entity with `trace_id: String`, `span_id: String`, `parent_span_id: Option<String>`, `name: String`, `start_time: SystemTime`, `duration: Duration`, `attributes: BTreeMap<String, String>`, `status: SpanStatus`.
  - `AlertRule`: Entity with `id: AlertId`, `metric: String`, `threshold: f64`, `comparison: AlertComparison`, `state: AlertState` (`Normal`, `Firing`).
- **Ports (`kai-domain::ports`)**:
  - `MetricsCollectorPort`:
    - `query_range(&self, query: &str, start: SystemTime, end: SystemTime, step: Duration) -> Result<Vec<MetricSeries>, RuntimeError>`
    - `current_system_metrics(&self) -> Result<SystemMetricsSnapshot, RuntimeError>`
  - `TraceIngestionPort`:
    - `query_traces(&self, filter: TraceFilter) -> Result<Vec<TraceSpan>, RuntimeError>`
- **Application (`kai-application`)**:
  - `ObservabilityService`: Downsamples high-frequency timeseries metrics, correlates trace spans with container logs, and evaluates threshold alert rules.
- **Adapters (`crates/kai-adapter-otel`)**:
  - Embedded OTLP receiver (gRPC and HTTP) accepting OpenTelemetry trace and metric payloads.
  - In-memory ring-buffer timeseries engine optimized for instant desktop graph rendering.
- **Presentation (`kai-ui`)**:
  - `MetricsView`: GPU-rendered vector line charts, CPU/Memory gauges, and custom dashboard tiles.
  - `TracesView`: Interactive flame-graph / waterfall span tree with latency distribution and trace-to-log drill-down.

---

## 3. Granular Tasks & Subtasks Checklist

- [ ] **3.1 Observability Domain Modeling (`kai-domain::observability`)**
  - [ ] Define `MetricSeries`, `DataPoint`, `MetricQuery`.
  - [ ] Define `TraceSpan`, `TraceId`, `SpanStatus`.
  - [ ] Define `MetricsCollectorPort` and `TraceIngestionPort` in `kai-domain::ports`.
- [ ] **3.2 OpenTelemetry & Timeseries Adapter (`crates/kai-adapter-otel`)**
  - [ ] Create crate `kai-adapter-otel` implementing OTLP ingestion.
  - [ ] Implement local ring-buffer timeseries storage (discarding data older than retention limit).
  - [ ] Implement Prometheus query parser for basic aggregation queries (`avg`, `sum`, `rate`).
  - [ ] Add architecture test rule in `kai-testkit`.
- [ ] **3.3 Application Layer (`kai-application::observability`)**
  - [ ] Implement `ObservabilityService` providing correlated span-to-log lookups.
  - [ ] Implement threshold evaluation background task firing notifications when CPU/RAM exceeds limits.
- [ ] **3.4 GPUI Presentation Layer (`kai-ui::observability`)**
  - [ ] Promote `Metrics` and `Traces` sidebar items in `model.rs` from `Planned` to `Live`.
  - [ ] Build GPU-rendered line chart primitive with hover tooltip inspection.
  - [ ] Build `MetricsView` with container CPU, RAM, Network I/O graphs.
  - [ ] Build `TracesView` with expandable waterfall tree of spans.
- [ ] **3.5 Testkit & Mock Verification**
  - [ ] Add `FakeMetricsCollector` and `FakeTraceIngestion` in `kai-testkit`.
  - [ ] Unit tests verifying timeseries downsampling and alert evaluation.

---

## 4. AI Guidance & Implementation Prompt

```markdown
### Goal: Implement Phase 11 Observability Platform
1. Domain:
   - In `crates/kai-domain/src/observability.rs`, define metrics and span entities.
2. Adapter:
   - In `crates/kai-adapter-otel/`, implement ring-buffer timeseries collector.
3. UI:
   - In `desktop/crates/kai-ui/src/metrics_view.rs` and `traces_view.rs`, build GPUI charts.
4. Verification:
   cargo test -p kai-adapter-otel
   cargo test --manifest-path desktop/Cargo.toml
```

---

## 5. Verification Commands
```bash
cargo test -p kai-domain --lib observability
cargo test -p kai-application --lib observability
cargo test -p kai-testkit --test architecture
```
