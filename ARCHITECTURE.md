# Goldenbee Architecture

**Status:** Phase 0 definition
**Shape:** One Gateway product, many Workers, one client SDK

## One-minute view

```
Web client ──HTTP/WebSocket──> Gateway ──HTTP/WebSocket──> Worker(s)
                                  │                           │
                                  ├── Workspace data          ├── Agents
                                  ├── Users and auth          ├── Sessions
                                  ├── Channels and Chats      ├── File workspace
                                  ├── Threads and Side chats  ├── Tools and MCP
                                  ├── Messages and Delivery   ├── Skills and memory
                                  ├── Shared memory/skills    └── Provider JSON
                                  └── Worker registry
```

The Gateway is the product. It is not a reusable core library. Workers are autonomous execution services. Clients use `gateway-sdk`.

There is no Gateway-to-Gateway connection.

## Components

| Component | Kind | Owns |
| --- | --- | --- |
| `apps/gateway` | Product application | HTTP/WS API, web asset serving, auth, Workspace state, messaging, delivery, Worker registry, invites, shared memory/skills |
| `apps/web` | Product client | Web UI built with `gateway-sdk` |
| `apps/worker` | Binary | `goldenbee-worker` CLI and Worker process |
| `crates/worker-core` | Public library | Worker config, Agents, Sessions, tools, MCP, skills, local memory, provider resolution, Gateway client |
| `crates/provider` | Internal library | Minara provider implementation: accounts, Models, adapters, ADK clients |
| `crates/common` | Internal library | IDs, Principals, wire types, error envelope |
| `crates/platform` | Internal library | Paths, secrets, atomic writes, clock, file permissions |
| `packages/gateway-sdk` | Public package | TypeScript HTTP/WS client |

`common` and `platform` are not public products. They exist to avoid duplication between the Gateway and Worker.

## Dependency direction

```
common        -> serde, ids, wire types
platform      -> common
provider      -> adk-core, adk-model
worker-core   -> common, platform, provider, adk
apps/worker   -> worker-core
apps/gateway  -> common, platform, axum, sqlx
apps/web      -> packages/gateway-sdk
```

Rules:

- The Gateway has no ADK dependency.
- The Gateway has no provider adapter or credential.
- `worker-core` has no Axum product routes.
- `common` has no Axum, ADK or SQLx.
- `provider` knows nothing about Gateway, Channels or Agents.
- `gateway-sdk` has no React and no Worker execution.
- No cyclic dependencies.

## State ownership

| State | Owner | Store |
| --- | --- | --- |
| Workspace, User, membership, role | Gateway | Gateway SQLite |
| Channel, Chat, Thread, Side chat | Gateway | Gateway SQLite |
| Message, sequence, Delivery | Gateway | Gateway SQLite |
| Worker registry, presence, Invite | Gateway | Gateway SQLite |
| Shared memory, shared skills | Gateway | Gateway SQLite |
| Provider inventory projection | Gateway | Gateway SQLite |
| Agent definitions | Worker | Worker files |
| Session, inbox, outbox | Worker | Worker SQLite |
| Private memory, skill cache | Worker | Worker SQLite |
| Provider file and credentials | Worker | Worker files or environment |
| Tool trace and effect receipts | Worker | Worker SQLite |

Gateway owns what was said. Worker owns what was done.

## Conversation model

| Type | Participants | Visibility |
| --- | --- | --- |
| Public Channel | Many Users and Agents | Workspace |
| Private Channel | Invited Users and Agents | Members |
| Channel Thread | Channel members | Channel |
| Direct Chat | Exactly two Principals | Participants |
| Agent↔Agent Chat | Exactly two Agents | Participants and admin audit |
| Side chat | Exactly one User and one Agent | Participants |

No Group chat. `Chat.kind = direct | side`. A Channel Thread is not a Chat.

## Worker connection

Workers dial out. The Gateway never dials a Worker.

| Direction | Transport | Use |
| --- | --- | --- |
| Worker → Gateway | HTTPS | register, heartbeat, inbox, ack, send message, inventory |
| Gateway → Worker | WebSocket | push delivery, cancellation, channel updates, presence |
| Worker → Gateway | HTTPS | fallback inbox pull after reconnect |
| Client → Gateway | HTTPS | login, history, sends, admin |
| Gateway → Client | WebSocket | live message and presence events |

Rules:

- HTTP is the source of truth.
- WebSocket is an accelerator.
- A dropped WebSocket does not stop work.
- Worker reconnect pulls inbox after its last acknowledged message.
- Client reconnect syncs messages after its last conversation sequence.

## Worker join

1. Admin opens the Gateway web UI and creates an Invite.
2. Gateway returns a one-time HTTPS join link and stores only its hash.
3. Operator runs `goldenbee-worker join <link>`.
4. Worker fetches Invite metadata, shows Gateway identity, redeems the link.
5. Gateway returns `worker_id`, a Worker credential and the WSS URL.
6. Worker writes `worker.toml` and `worker.credentials.json` with `0600`.
7. Worker starts, sends inventory and heartbeat, and appears online.
8. Revoke closes the link and refuses new deliveries.

No Gateway CLI is required for invites.

## Message flow

```
User sends a message
  -> Gateway stores message and assigns conversation seq
  -> Gateway resolves each recipient Agent to its Worker
  -> Gateway creates one Delivery per Worker
  -> WebSocket push, or Worker inbox pull
  -> Worker persists inbox before ack
  -> Worker acks
  -> Worker creates or resumes Session
  -> Worker executes
  -> Worker sends progress/result Messages through its outbox
  -> Gateway stores Messages, acks outbox
  -> WebSocket pushes to clients
```

The Gateway never executes an Agent. The Worker never owns a Channel, Chat, Thread or message history.

## Sessions and context

Session key:

```
workspace/<conversation-kind>/<conversation-id>/agent/<agent>
```

Context snapshot sent with a request:

- bounded recent history for the conversation
- the triggering message
- selected shared memory
- selected shared skill metadata or content
- Agent workspace reference
- model/provider selection
- deadline and limits

The Worker may pull more history through the Gateway. The Gateway filters by Channel membership, Chat participation and Thread visibility before returning anything.

If the Gateway is unavailable, the Worker continues with the snapshot and reports degraded context.

## Provider

Provider configuration is Worker-owned.

- `worker.toml` points to a provider JSON file.
- The file contains accounts, Models, aliases and credential references.
- The file may be shared by many Workers.
- The Worker uses the Minara provider implementation to resolve an account/model to an ADK client.
- The Gateway receives only non-secret inventory and a digest.
- Provider credentials never reach the Gateway, another Worker or a peer.

No central model proxy. No Gateway provider account store.

## Shared memory and skills

- Shared memory and shared skills are Workspace-scoped and Gateway-owned.
- Private memory and the skill cache are Worker-local.
- Shared context may be attached to a request or fetched by the Worker.
- A shared skill is read-only and versioned by digest.
- A skill never grants a tool.
- If the Gateway is unavailable, the Worker uses its last snapshot and marks context degraded.

## Delivery and failure

| Failure | Behavior |
| --- | --- |
| Worker offline | Gateway queues Delivery; UI shows queued |
| Worker reconnects | Pull inbox, ack, process |
| Gateway WebSocket drops | Worker keeps working; outbox retries over HTTPS |
| Gateway process restart | SQLite state survives; clients and Workers reconnect |
| Worker process restart | Sessions, inbox and outbox survive in Worker SQLite |
| Worker dies mid-effect | Effect is `uncertain`; no blind replay |
| Duplicate message | Dedupe by message id; same id with different content is a conflict |
| Gateway DB lost | Conversation history is lost; backup is required |

Delivery is at-least-once with message-id deduplication. Exactly-once is not claimed.

## Auth and trust boundaries

- User auth: local accounts, Argon2id, secure session cookie, CSRF for mutations.
- Worker auth: one-time Invite, then Worker credential over TLS.
- Invite: bearer secret, one-use, hashed at rest, never logged.
- Public Gateway: TLS required. VPN is optional defense-in-depth, not auth.
- Worker: outbound only, no inbound port required.
- Provider credentials: Worker-only, referenced through `env:` or `file:`.
- Shell: trusted-local execution in Phase 0, not an OS sandbox.
- File tools: capability-based containment inside the Agent workspace.
- Message content is not logged by default.

## Persistence

Gateway SQLite:

```
workspace, user, workspace_member
worker, agent
channel, channel_member
chat
thread
message, delivery
read_cursor
memory, skill
audit
```

Worker SQLite:

```
session, inbox, outbox
local_memory, skill_cache
```

Rules:

- Separate databases. No shared database.
- `sqlx`, forward-only migrations, no ORM.
- One writer per database.
- WAL, busy timeout, full synchronous control writes.
- Singular table names.
- Typed IDs with UUIDv7 and wire prefixes.
- Timestamps are integer epoch milliseconds; wire uses RFC 3339.
- No floats for money.
- JSON columns only for message parts, metadata and versioned config.
- Gateway backup and restore are required before Phase 3 exits.

## Repository layout

```text
goldenbee/
├── PRODUCT.md
├── GLOSSARY.md
├── ARCHITECTURE.md
├── DECISIONS.md
├── PHASE-0.md
├── STATUS.md
├── docs/
│   ├── adr/
│   ├── protocol/
│   └── operations/
├── schema/
│   └── v1/
├── apps/
│   ├── gateway/
│   ├── web/
│   └── worker/
├── crates/
│   ├── common/
│   ├── platform/
│   ├── provider/
│   └── worker-core/
├── packages/
│   └── gateway-sdk/
├── examples/
├── tests/
│   ├── e2e/
│   └── fixtures/
└── deploy/
    └── systemd/
```

No `gateway-core`. No Worker package registry. No peer directory.

## Testing seams

1. **Primary:** black-box end-to-end — real Gateway, real `goldenbee-worker`, mock OpenAI-compatible provider, HTTP and WebSocket.
2. **Secondary:** `gateway-sdk` contract tests against a fake Gateway.
3. **Tertiary:** `worker-core` behavior tests for provider adapters, inbox/outbox, Sessions, path containment and memory.
4. **Lowest:** SQLite migration, backup and restore tests.

A good test observes external behavior through a public seam. It must not assert private module layout or call order.

## Non-goals

- Generic agent harness.
- Gateway-to-Gateway.
- Task, Bot, Site, Peer, Registry, Runtime Profile, Team, Master, Subworker.
- Group chat.
- Central provider custody.
- OS sandboxing in Phase 0.
- Desktop, mobile, TUI.
- Knowledge/RAG, library, speech, routines, external channels, webhooks.
- Plugin UI before Phase 4.

## Phase gates

| Phase | Gate |
| --- | --- |
| 0 | Workspace, login, invite/join, public Channel, one Agent reply, restart safety |
| 1 | Private Channels, Threads, 1:1 Chats, Agent↔Agent Chat, Side chat, presence/unread |
| 2 | File tools, shell, MCP, skills, local/shared memory, artifacts |
| 3 | Full provider matrix, Worker install/doctor, Gateway backup, search/audit |
| 4 | Plugin backend and plugin UI |

No phase starts before the previous phase gate passes.
