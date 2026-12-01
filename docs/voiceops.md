# Kiri VoiceOps

> **Your server breaks. Kiri calls you. You talk. Kiri fixes it.**

Kiri VoiceOps is a voice-first operations agent inside the Kai desktop app.
It watches Docker, detects real failures, investigates them from real
container data, phones the owner, talks with them in Kannada, English or
both, and fixes the problem only with their explicit approval. Then it
proves the fix worked.

```
DOCKER FAILURE → INVESTIGATION → OUTBOUND CALL → LIVE CONVERSATION
              → OWNER APPROVAL → DOCKER RECOVERY → VERIFICATION
```

Everything is Rust: the agent, the Docker client, the Gemini and Twilio
integrations, audio, storage, the GPUI desktop and the demo controls.

| Dashboard | Incidents |
|---|---|
| ![Dashboard](images/voiceops-dashboard.png) | ![Incident](images/voiceops-incidents.png) |
| **Voice** | **Phone** |
| ![Voice](images/voiceops-voice.png) | ![Phone](images/voiceops-phone.png) |

Screenshots of the app on Linux against a real Docker engine during the demo failure, before Gemini and Twilio keys were added (so voice and calls show as not configured).

## Architecture

VoiceOps extends Kai's existing hexagonal architecture. The architecture
tests in `crates/kai-testkit/tests/architecture.rs` enforce the layering.

```
                 driving adapters                      driven adapters
  ┌──────────────────────────────┐        ┌──────────────────────────────────┐
  │ kai-ui (GPUI)  Dashboard,    │        │ kai-adapter-kiri   Docker Engine │
  │   Voice, Phone, Incidents    │        │   API: events, inspect, logs,    │
  │ kai-adapter-twilio server    │        │   stats, start/stop/restart      │
  │   /twilio/status (signed)    │        │ kai-adapter-gemini Gemini Live   │
  │   /twilio/media  (WebSocket) │        │ kai-adapter-twilio Calls REST    │
  └──────────────┬───────────────┘        │ kai-adapter-audio  mic/speakers  │
                 │ PhoneCallGateway        │ kai-adapter-sqlite history/audit │
                 ▼                         └──────────────▲───────────────────┘
  ┌────────────────────────────────────────────────────────┴───────────────────┐
  │ kai-application::voiceops  (std only)                                       │
  │  detection → investigation → phone notifier ─┐                              │
  │  conversation (ONE agent for desktop + phone) ├─ tools ─ safety guard ─ executor │
  │  desktop voice ──────────────────────────────┘   (approvals, restrictions,   │
  │                                                    verification, audit)       │
  └────────────────────────────────────────────────────────────────────────────┘
  ┌────────────────────────────────────────────────────────────────────────────┐
  │ kai-domain::voiceops  (std only): Incident, ApprovalRequest, Restriction,   │
  │  CallRecord, AuditEvent, AudioChunk, ToolSpec/ToolValue, ports               │
  └────────────────────────────────────────────────────────────────────────────┘
```

| Layer | Where | What |
|---|---|---|
| Domain | `crates/kai-domain/src/voiceops/` | Entities, state machines (incident stages), safety rules, ports. No dependencies. |
| Application | `crates/kai-application/src/voiceops/` | Detection, investigation, the safety guard, execution and verification, the shared conversation orchestrator, phone notification, desktop voice, `VoiceOpsService`. |
| Docker | `crates/kai-adapter-kiri` | The existing Kiri engine adapter, extended with diagnostics (logs, stats, health, restart count). It works with any Docker-compatible socket. |
| Gemini | `desktop/crates/kai-adapter-gemini` | `VoiceModel` over the [`gemini-live`](https://crates.io/crates/gemini-live) crate (jacoblincool/gemini-live-rs). |
| Twilio | `desktop/crates/kai-adapter-twilio` | Outbound calls, signed callbacks, bidirectional Media Streams, μ-law codec. |
| Audio | `desktop/crates/kai-adapter-audio` | cpal (CoreAudio on macOS). |
| Storage | `desktop/crates/kai-adapter-sqlite` | Incidents, calls, approvals, restrictions and the audit trail. |
| UI | `desktop/crates/kai-ui/src/voiceops/` | GPUI screens using Kai's theme tokens and components. |
| Composition | `desktop/crates/kai-desktop/src/voiceops.rs` | Reads settings and wires the adapters. |

### How a phone incident flows

1. **Detect.** The monitor follows Docker `/events`. For a `die`, `oom` or
   `health_status: unhealthy` event it inspects the container (exit code,
   restart count, OOM flag, health). The detector keeps a sliding window per
   container. One crash opens a WARNING. Reaching the restart threshold, an
   OOM kill, or an unhealthy critical container makes it CRITICAL. Later
   signals become evidence on the *same* incident, so there are no
   duplicates. A container that was stopped on purpose, exited cleanly
   (code 0), or is being restarted by Kiri itself is ignored. A cooldown
   follows each closed incident.
2. **Investigate.** Kiri gathers inspection, the last 80 log lines (secrets
   redacted), stats, recent events and every other container's state. It
   splits *facts* (from Docker) from *hypotheses* (inferred). A dependency
   named in the logs is checked against its real container, so a healthy
   PostgreSQL is reported as healthy rather than blamed.
3. **Call.** The calling policy checks: enabled, configured, severity at or
   above `KIRI_CALL_MIN_SEVERITY`, one call at a time, per-container
   cooldown, and attempts under `KIRI_MAX_CALL_ATTEMPTS`. Twilio gets inline
   TwiML: `<Connect><Stream url="wss://…/twilio/media">` with the call's ID
   and a 256-bit single-use token as stream parameters. Busy, no-answer and
   failed calls are retried after `KIRI_CALL_RETRY_SECONDS` until the
   attempts run out. The incident then shows *call failed*. It is never
   marked notified without provider confirmation.
4. **Talk.** When the stream connects, the token is checked (constant time,
   single use) and the conversation starts. Twilio's μ-law 8 kHz audio is
   decoded to PCM16 and sent to Gemini (the Live API resamples input).
   Gemini's 24 kHz PCM is low-pass filtered, decimated to 8 kHz, μ-law
   encoded and sent back in 20 ms frames. When the owner talks over Kiri,
   Gemini signals `interrupted` and Kiri sends Twilio `clear`.
5. **Approve.** The model can only *request* changes. `restart_container`
   returns a read-back ("I am going to restart payment-service only.
   PostgreSQL will not be modified. Do you approve?"). The owner's answer is
   taken from Gemini's input transcription *after* the read-back and
   classified in Rust: a Kannada/English lexicon, where anything with a "no"
   in it, or anything unclear, is not a yes. The keypad also works (1
   approve, 2 deny). Approvals belong to one conversation, expire after
   `KIRI_APPROVAL_TTL_SECONDS`, are voided by a newer request, are cancelled
   when the call drops, and execute exactly once.
6. **Execute and verify.** Restrictions and state are re-checked against the
   container as it is now. The action runs through Kai's existing
   `ContainerService`. Then Kiri inspects repeatedly until the container is
   running, healthy (when it has a health check) and stable, or the time
   runs out. Only that verdict is reported, honestly in both cases.
7. **Record.** Every step is in the audit trail with incident, call,
   conversation and approval IDs. Latencies are measured from stored
   timestamps.

The desktop **Voice** screen uses the same conversation, tools, guard and
audit. Only the channel differs (microphone and speakers, plus
Approve/Deny buttons for that session's pending approvals).

## Tools the model can use

| Tool | Effect |
|---|---|
| `get_incident`, `list_containers`, `inspect_container`, `get_container_logs`, `get_container_stats`, `get_container_health`, `get_docker_events`, `list_restrictions` | Read-only, run directly |
| `restart_container`, `start_container`, `stop_container` | **Request approval only**: returns the read-back and an `approval_id` |
| `confirm_action` | After the owner answers: Rust classifies the answer, executes, verifies and returns the verified result |
| `add_restriction` | Records "don't touch X", "don't stop anything", "only X" or read-only, for the incident on every channel |
| `end_conversation` | Ends the call after the goodbye has played (Twilio mark echo) |

There is no shell, exec, remove or kill tool. Unknown tools are refused.

## Setup

### 1. Credentials

```bash
mkdir -p ~/.kiri
```

```bash
cp demo/voiceops/voiceops.env.example ~/.kiri/voiceops.env
```

```bash
chmod 600 ~/.kiri/voiceops.env
```

Fill in `GEMINI_API_KEY`, the `TWILIO_*` values, `KIRI_OWNER_PHONE_NUMBER`,
`KIRI_OWNER_NAME` and `KIRI_PUBLIC_BASE_URL`. Kai warns if the file is
readable by others. Environment variables override the file. Secrets are
never logged. Anything missing only disables that feature: without Gemini
there is no voice, without Twilio there are no calls, and monitoring and
investigation still run.

With a Twilio trial account you can only call numbers verified in the
Twilio console, and calls start with a short trial message.

### 2. Expose the webhook server (Twilio must reach it)

Kai listens on `KIRI_TWILIO_LISTEN` (default `127.0.0.1:8787`). Twilio
cannot reach localhost, so use an HTTPS tunnel that supports WebSockets,
for example:

```bash
cloudflared tunnel --url http://127.0.0.1:8787
```

or

```bash
ngrok http 127.0.0.1:8787
```

Put the printed `https://…` URL in `KIRI_PUBLIC_BASE_URL`. Only
`/twilio/status`, `/twilio/media` and `/health` are served. Status callbacks
must carry a valid `X-Twilio-Signature`. Media streams must present their
call's single-use token (and a valid signature when Twilio sends one).
Keep the listener on 127.0.0.1 so only the tunnel reaches it.

### 3. Docker

Kai uses Kiri's engine by default. To use Docker Desktop, Colima or
OrbStack instead, set `KIRI_DOCKER_ENDPOINT=unix:///var/run/docker.sock`
or pass `--socket`.

### 4. Run

```bash
cd desktop && cargo run --release --bin kai
```

Kai opens on **Kiri VoiceOps**. Its log is `~/Library/Logs/Kai/kai.log` on
macOS. History is stored in `~/Library/Application Support/Kiri VoiceOps/voiceops.db`.

## Demo

```bash
docker compose -f demo/voiceops/docker-compose.yml up -d
```

```bash
cd desktop && cargo run --bin kiri-demo -- --dir ../demo/voiceops status
```

1. Start Kai and check the header: **Docker monitoring** is green.
   Optionally set `KIRI_CALL_ENABLED=true` (or switch calls on in the
   **Phone** tab).
2. Trigger the failure:

   ```bash
   cd desktop && cargo run --bin kiri-demo -- --dir ../demo/voiceops trigger
   ```

   payment-service really crashes with `database connection timeout` and
   Docker restarts it four times, then gives up. PostgreSQL stays healthy.
3. Kiri detects the failure (WARNING, then CRITICAL), investigates, and the
   **Incidents** tab shows facts, hypotheses, logs and the timeline.
4. Your phone rings. Answer: Kiri introduces the problem. Then, for example:
   - "Yes, heli." Kiri explains, using real numbers.
   - "Logs check maadu." Kiri reads the real logs.
   - "PostgreSQL touch maadbeda." Kiri records the restriction. Asking it to
     restart postgres is now refused by Rust, which is the safety demo.
   - "Restart payment-service." Kiri reads back the exact action; answer
     "Haudu" (or press 1).
   - Kiri restarts it, verifies "running, healthy" and says so.
5. The dashboard shows the whole timeline, latencies and audit trail. They
   are still there after a restart of Kai.

Reset for another run:

```bash
cd desktop && cargo run --bin kiri-demo -- --dir ../demo/voiceops restore
```

`trigger --hard` makes every start fail. Kiri then reports that recovery
failed, with the reason, instead of claiming success.

The same flow works on the desktop without a phone: **Voice** tab →
microphone → "Kiri, server alli yenu problem ide?".

## Security notes

- **Docker socket:** access to it is root-equivalent on the host. Never
  expose it over a network. VoiceOps only reaches it locally and can only
  restart, start or stop. Use `KIRI_ALLOWED_OPERATIONS`,
  `KIRI_PROTECTED_CONTAINERS` and `KIRI_MONITORED_CONTAINERS` to narrow
  this further.
- **The AI never executes.** The model's requests go through
  `kai-application::voiceops::safety::Guard`, which re-validates
  everything, at request time and again at execution.
- **Inbound requests:** callbacks are HMAC-SHA1 signature-checked. Media
  streams need a per-call single-use token, compared in constant time and
  burned on the first attempt. Message sizes are bounded.
- **Data minimisation:** inspections never include environment variables.
  Logs are capped (100 lines for the model, 400 characters per line) and
  credential-like values are redacted. Phone numbers are masked
  everywhere except the call request itself.
- **Bounded resources:** every audio queue is bounded and drops audio
  rather than growing. History tables and in-memory views are capped.

## Tests

```bash
cargo test -p kai-domain -p kai-application -p kai-testkit -p kai-adapter-kiri
```

```bash
cd desktop && cargo test -p kai-ui -p kai-desktop -p kai-adapter-gemini -p kai-adapter-twilio -p kai-adapter-audio -p kai-adapter-sqlite
```

The whole workflow against a real engine and the demo (opt-in). Only the
model's side of the conversation and the telephony provider are scripted:

```bash
docker compose -f demo/voiceops/docker-compose.yml up -d
```

```bash
KAI_TEST_KIRI_SOCKET=/var/run/docker.sock KAI_TEST_DEMO_DIR=$PWD/demo/voiceops cargo test -p kai-adapter-kiri --test voiceops_real_docker -- --nocapture
```

Real Gemini audio and real Twilio calls need your credentials, a tunnel and
a phone. Test them with the steps above, starting with **Phone → Test call**.
