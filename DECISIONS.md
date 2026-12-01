# Goldenbee Decisions

Architecture decisions that constrain the product. Each decision is durable until a later decision explicitly replaces it.

| ID | Decision | Status |
| --- | --- | --- |
| D001 | Goldenbee is a product, not a generic harness | Accepted |
| D002 | Gateway is one full product; no `gateway-core` | Accepted |
| D003 | Public surfaces are `worker-core` and `gateway-sdk` | Accepted |
| D004 | Workspace is the tenant; no site | Accepted |
| D005 | One Worker belongs to one Workspace; no Gateway-to-Gateway | Accepted |
| D006 | Worker owns provider JSON; Minara provider implementation | Accepted |
| D007 | Gateway owns shared memory/skills; Worker owns private memory | Accepted |
| D008 | Worker owns Sessions and outbox; Gateway owns messages | Accepted |
| D009 | HTTP is truth; WebSocket is an accelerator | Accepted |
| D010 | Chat replaces DM; no Group chat | Accepted |
| D011 | Channel Thread and Side chat are different | Accepted |
| D012 | No Task, Bot, Peer, Registry, Runtime Profile, Team | Accepted |
| D013 | Delivery is at-least-once with idempotency | Accepted |
| D014 | Separate SQLite stores, `sqlx`, no ORM | Accepted |
| D015 | Typed prefixed IDs; singular tables; integer millis | Accepted |
| D016 | Local user auth; web UI invites; CLI join | Accepted |
| D017 | Canonical Agent address is `worker/agent` | Accepted |
| D018 | Test through a small number of public seams | Accepted |
| D019 | Every phase ends with a runnable gate | Accepted |
| D020 | Provider file may be shared; Worker config may override selection | Accepted |
| D021 | No central provider custody | Accepted |
| D022 | No Worker package system in Phase 0 | Accepted |
| D023 | One Worker process hosts many Agents | Accepted |
| D024 | Minara code must be relicensable before copying | Open legal gate |

---

## D001: Goldenbee is a product, not a generic harness

**Decision:** Goldenbee is a self-hosted, Slack-like agent workspace. It is not a framework for third parties to build another harness.

**Why:** The old harness optimized for hypothetical consumers, package registries, peers and generic runtimes. That produced breadth before a usable product.

**Consequences:** Product vocabulary wins. Generic extension surfaces are removed unless a real product feature needs them.

**Rejected:** A generic Worker/Gateway/Client harness with a package registry and external SDK ecosystem.

## D002: Gateway is one full product; no `gateway-core`

**Decision:** The Gateway is one application. Its modules live in `apps/gateway`. There is no reusable `gateway-core` library and no second Gateway implementation.

**Why:** A single product does not need a core crate boundary. The old split added indirection, duplicate types and tests for a second mode that did not exist.

**Consequences:** Gateway behavior is tested through the Gateway application. Internal modules still have one owner and clean boundaries.

**Rejected:** `gateway-core` plus a thin HTTP adapter. Peer Gateway as a second mode.

## D003: Public surfaces are `worker-core` and `gateway-sdk`

**Decision:** The only public build surfaces are `worker-core` for Workers and `gateway-sdk` for clients. `common`, `platform` and `provider` are internal.

**Why:** Two public surfaces are enough to build the product. Everything else is implementation detail.

**Consequences:** `common` and `platform` may change without compatibility promises. Public APIs on `worker-core` and `gateway-sdk` are documented and tested.

**Rejected:** Public Gateway core, public common crate, public provider SDK, public UI kit as a product.

## D004: Workspace is the tenant; no site

**Decision:** A Workspace is the company boundary. There is no site, branch or machine entity.

**Why:** Site added a grouping layer without a product action. A Worker belongs to a Workspace directly.

**Consequences:** Worker names are unique per Workspace. Channels, Chats, shared memory and shared skills are Workspace-scoped. `machine` may appear as metadata, never as an entity.

**Rejected:** Gateway → site → Worker. Machine table.

## D005: One Worker belongs to one Workspace; no Gateway-to-Gateway

**Decision:** A Worker connects to exactly one Gateway and belongs to exactly one Workspace. There is no peer Gateway, relay or cross-Gateway worker sharing.

**Why:** Peering created a second trust domain, credential custody problems and relay state for a feature the product does not need.

**Consequences:** To serve two Workspaces, run two Worker instances. Provider custody stays with the Worker owner. Worker links are always direct.

**Rejected:** Gateway peering, pair links, relay records, shared Worker across Gateways.

## D006: Worker owns provider JSON; Minara provider implementation

**Decision:** Provider accounts, Models, adapters and credentials belong to the Worker. `worker.toml` points to a provider JSON file. The Minara provider implementation supplies adapter resolution and ADK construction.

**Why:** Workers must continue when the Gateway is unavailable. Provider keys belong on the machine that executes the model. The Minara implementation is already proven.

**Consequences:** The Gateway shows provider inventory and digest only. Credentials never reach the Gateway. A shared provider file can serve many Workers.

**Rejected:** Gateway-owned provider accounts and grants. Gateway model proxy. A second provider abstraction.

## D007: Gateway owns shared memory/skills; Worker owns private memory

**Decision:** Shared Workspace memory and the shared skill catalog are Gateway-owned. Session and Agent-private memory, plus the skill cache, are Worker-owned.

**Why:** Shared knowledge must cross Workers and survive a Worker replacement. Private context must not leak across Agents or Workers.

**Consequences:** Shared context is attached to requests or fetched by the Worker. If the Gateway is unavailable, the Worker continues with its last snapshot. No automatic upload of private memory.

**Rejected:** All memory on Worker. All memory on Gateway. Automatic global memory pool.

## D008: Worker owns Sessions and outbox; Gateway owns messages

**Decision:** The Worker owns the Session, workspace, tools, inbox and outbox. The Gateway owns Channels, Chats, Threads, messages and Delivery.

**Why:** This is the Slack model. The Gateway records what was said; the Worker owns what was done. A dropped link must not stop work.

**Consequences:** Results travel as messages. The full Session and tool trace stay on the Worker. The Gateway never needs the full Session to render a conversation.

**Rejected:** Gateway-owned Turn execution. Worker-owned transcript. Full session streaming to the Gateway.

## D009: HTTP is truth; WebSocket is an accelerator

**Decision:** HTTP carries commands, history, inbox, ack and sends. WebSocket only pushes live events. A dropped WebSocket must not lose data or stop work.

**Why:** WebSocket-only delivery made reconnects and recovery complex. HTTP gives idempotency, cursors and simple retries.

**Consequences:** Client reconnect syncs through HTTP. Worker reconnect pulls inbox through HTTP. WebSocket can be unavailable without correctness loss.

**Rejected:** WebSocket as the only transport. JSON-RPC worker link. SSE as the only client transport.

## D010: Chat replaces DM; no Group chat

**Decision:** A 1:1 conversation is a `Chat`. `Chat` has exactly two Principals. Group privacy uses a private Channel. No Group chat.

**Why:** “DM” carried Slack-specific baggage and collided with the need for a product term. `Chat` is the canonical 1:1 entity.

**Consequences:** `Chat.kind = direct | side`. User↔User, User↔Agent and Agent↔Agent are allowed pairs. Adding a third participant is refused.

**Rejected:** Group DM. Chat as a synonym for Channel. Room as an entity.

## D011: Channel Thread and Side chat are different

**Decision:** A Channel Thread is a reply chain visible to Channel members. A Side chat is a Chat with `kind = side`, linked to a Channel message, visible only to one User and one Agent.

**Why:** Replies and private follow-ups have different visibility and different context. One concept cannot serve both.

**Consequences:** A Side chat is not a Thread. A Thread is not a Chat. The Channel shows only a Side chat notice.

**Rejected:** Private Thread. Sub-thread. Group DM for private follow-up.

## D012: No Task, Bot, Peer, Registry, Runtime Profile, Team

**Decision:** These are not product concepts and must not appear in product vocabulary.

**Why:** They were generic-harness concepts. The product uses messages, Sessions, Workers and Agents.

**Consequences:** Work state is message and Delivery metadata. Group work is a Channel. Agent identity is Agent, not Bot.

**Rejected:** Reintroducing them under new names.

## D013: Delivery is at-least-once with idempotency

**Decision:** Delivery is at-least-once. Message ids deduplicate. A duplicate id with different content is a conflict. Exactly-once is not claimed.

**Why:** Distributed delivery across a Gateway, a Worker and a model cannot provide exactly-once side effects. Idempotency is honest and testable.

**Consequences:** Worker writes inbox before ack and outbox before send. Uncertain effects are reported as uncertain. No blind replay.

**Rejected:** Exactly-once claim. Automatic retry after an unsettled effect.

## D014: Separate SQLite stores, `sqlx`, no ORM

**Decision:** Gateway and Worker have separate SQLite databases. Use `sqlx` and forward-only migrations. No ORM.

**Why:** Explicit SQL keeps ownership visible. Two stores prevent accidental shared-state coupling. An ORM added an entity layer and duplicate schema authority.

**Consequences:** One writer per database. WAL, busy timeout and full synchronous control writes. Backup and restore are part of Phase 3.

**Rejected:** SeaORM. Shared database. Postgres in Phase 0.

## D015: Typed prefixed IDs; singular tables; integer millis

**Decision:** IDs are typed newtypes with UUIDv7 and wire prefixes. Tables are singular. Timestamps are integer epoch milliseconds in storage and RFC 3339 on the wire.

**Why:** Typed IDs prevent accidental cross-entity use. Prefixed wire IDs are readable. Integer millis sort and index cleanly.

**Consequences:** Prefixes: `ws_`, `usr_`, `wkr_`, `agt_`, `chn_`, `cht_`, `thr_`, `msg_`, `dlv_`, `ses_`, `inv_`, `prv_`, `mdl_`, `evt_`. No floats for money.

**Rejected:** Raw UUIDs everywhere. Plural table names. String timestamps in SQLite.

## D016: Local user auth; web UI invites; CLI join

**Decision:** Phase 0 uses local users, Argon2id passwords and secure session cookies. Invites are created in the web UI. Workers join with one CLI command.

**Why:** Multi-user Slack-like behavior needs real users. A Gateway CLI invite flow is unnecessary when the product has a UI.

**Consequences:** No static caller token as the only auth. Invite is a one-time bearer secret. Join writes config and credential and starts by default.

**Rejected:** Gateway CLI invites. Shared static Worker secret. OIDC in Phase 0.

## D017: Canonical Agent address is `worker/agent`

**Decision:** The canonical address is `worker/agent`. `@agent` is a display shortcut when unique inside the Workspace.

**Why:** The Worker qualifier is unambiguous. The short form is convenient for conversations.

**Consequences:** Ambiguous `@agent` is an error, never a guess. The API accepts the canonical form.

**Rejected:** `agent@worker` as the canonical form. Global Agent names.

## D018: Test through a small number of public seams

**Decision:** Primary seam is black-box end-to-end: real Gateway, real Worker, mock provider, HTTP and WebSocket. Secondary seams are `gateway-sdk` contract and `worker-core` behavior. Store tests are lowest.

**Why:** The old code had many tests that asserted internal layout and missed the product journey.

**Consequences:** Tests must observe external behavior. No test asserts private module call order. Phase acceptance uses the primary seam.

**Rejected:** Per-module mocks as the main proof. UI-only tests as product proof.

## D019: Every phase ends with a runnable gate

**Decision:** Each phase ends with a clean-checkout acceptance journey. No next phase starts before the gate passes.

**Why:** The old harness shipped breadth before one journey was trusted.

**Consequences:** `make check` and `make accept` are phase gates. `STATUS.md` records commands and results.

**Rejected:** Status based on code volume or merged tickets.

## D020: Provider file may be shared; Worker config may override selection

**Decision:** A provider JSON file may be shared by many Workers. `worker.toml` may set `default`, `allow` and `aliases` only. Accounts and Models live in the provider file.

**Why:** One catalog, many Workers avoids credential and model drift. Per-Worker selection is still needed.

**Consequences:** Provider digest is reported for drift. A bad account is unhealthy, not fatal to every Agent. Reload is explicit and atomic.

**Rejected:** Full account duplication per Worker. Automatic hot reload.

## D021: No central provider custody

**Decision:** The Gateway never stores or proxies provider credentials.

**Why:** A hosted Gateway should not hold every branch's model keys. Workers must work when the Gateway is down.

**Consequences:** Provider inventory is read-only. A future central key service requires a separate decision and a proxy.

**Rejected:** Gateway grants, vault, model proxy.

## D022: No Worker package system in Phase 0

**Decision:** One generic `goldenbee-worker` binary. Agents are files. Tools are builtins. Plugins come later.

**Why:** A package system was a major source of harness complexity. The product needs Workers, not a distribution ecosystem.

**Consequences:** No OCI, registry, signature or package upgrade in Phase 0. Add plugins only when the product needs them.

**Rejected:** Worker package registry. OCI distribution. Marketplace.

## D023: One Worker process hosts many Agents

**Decision:** Phase 0 runs one Worker process with many Agents. Each Agent has its own Session and workspace namespace.

**Why:** Simpler operations. One process is enough for the first product.

**Consequences:** A process crash affects all Agents on that Worker. Per-Agent process isolation is a later decision.

**Rejected:** One process per Agent in Phase 0. Container-per-Agent.

## D024: Minara code must be relicensable before copying

**Decision:** No Minara source is copied into this Apache-2.0 repository until ownership and relicensing rights are confirmed.

**Why:** The Minara repository declares a proprietary license. Copying it into an Apache-2.0 product is a legal risk.

**Consequences:** Until confirmed, port behavior and write new code. `crates/provider` is blocked by this gate.

**Rejected:** Copy first, resolve licensing later.
