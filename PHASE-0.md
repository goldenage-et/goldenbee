# Phase 0 — First usable Workspace

**Goal:** A person can create a Workspace, invite a Worker from another machine, join it with one command, configure a provider file, and talk to one Agent in a public Channel. Restarting either side does not lose the result.

**Status:** ready for implementation
**Tickets:** 01–08
**Gate:** `make check` and `make accept` pass from a clean checkout.

## What Phase 0 delivers

| Area | Delivered |
| --- | --- |
| Gateway | Workspace, local users, login, roles, invite link, Worker registry, public Channel, messages, Delivery, Agent directory, provider inventory |
| Worker | `goldenbee-worker join`, config, credentials, provider JSON, one Agent, Session, inbox/outbox, result message |
| Web | Login, Workspace shell, public Channel, message stream, Worker directory, invite dialog, Agent presence |
| Reliability | Gateway restart, Worker restart, result queued while offline, duplicate delivery dedupe |
| Evidence | `make check`, `make accept`, `STATUS.md` |

## What Phase 0 does not deliver

- Private Channels.
- Threads.
- Chats, Agent↔Agent Chats or Side chats.
- File tools, shell, MCP, skills, memory or artifacts.
- Multiple Agents per Channel mention.
- Search, notifications, audit UI.
- Worker install as a systemd service.
- Gateway backup and restore.
- Plugins.
- OIDC or SSO.
- Multi-Workspace users.

## Users in Phase 0

| User | Can do |
| --- | --- |
| Owner | Everything an admin can do |
| Admin | Create users, generate invites, revoke Workers, create public Channels |
| Member | Log in, join public Channels, send messages, mention an Agent |
| Worker operator | Join and run one Worker with one Agent |
| Agent | Receive a request, execute one model turn, send a result |

## Phase 0 journey

### 1. Start the product

```bash
make setup
make dev
```

Expected:

- Gateway health endpoint is ready.
- Web UI is reachable.
- First-run setup asks for Workspace name, owner name, email and password.

### 2. Create the Workspace

The owner creates the Workspace and logs in. The empty shell shows:

```
Workspace: Acme
Channels: none
Workers: none
```

### 3. Invite a Worker

In **Workers → Add Worker**, the admin sets:

- Worker name: optional.
- Expiry: 15 minutes, 1 hour or 24 hours.

The UI shows a one-time join link.

### 4. Join the Worker

On another machine:

```bash
goldenbee-worker join https://gateway.example.com/join/<code>
```

Expected:

```
Workspace: Acme
Worker:    engineering-lab
Joined.
Config:    ./worker.toml
Secret:    ./worker.credentials.json
Agents:    none yet
```

The Worker starts and appears online in the Gateway.

### 5. Configure provider and Agent

`worker.toml`:

```toml
[gateway]
url = "wss://gateway.example.com/worker"
worker_id = "wkr_..."
credential_file = "./worker.credentials.json"

[worker]
name = "engineering-lab"
data_dir = "./data"
workspace_root = "./workspace"

[provider]
file = "./providers.json"
default = "mock/echo"

[agents]
dir = "./agents"
```

`providers.json` uses a mock account for the acceptance journey:

```json
{
  "version": 1,
  "accounts": [
    {
      "id": "mock",
      "adapter": "mock",
      "auth": "none",
      "enabled": true,
      "models": [
        {
          "id": "echo",
          "label": "Echo",
          "mode": "chat",
          "enabled": true,
          "tool_calling": false
        }
      ]
    }
  ],
  "aliases": {
    "default": "mock/echo"
  }
}
```

`agents/assistant/AGENT.md`:

```markdown
---
name: assistant
model: default
---

You are the Phase 0 assistant. Reply with a short, direct answer.
```

Restart or reload the Worker. The Gateway shows:

```
Worker: engineering-lab   online
  Agent: assistant        idle
  Provider: mock          healthy, 1 model
```

### 6. Create a Channel and talk to the Agent

A member creates `#general` and sends:

```
@assistant hello from Phase 0
```

Expected:

- The message appears immediately.
- Delivery shows `queued → delivered → working → acked`.
- The Agent replies in `#general` with a result message.
- The result is stored after a Gateway reload.
- The full Session is not rendered in the Channel.

### 7. Restart and reconnect

1. Stop the Gateway. Send another `@assistant` message after restart.
2. Stop the Worker while a request is queued. Start it again. The request is delivered.
3. Stop the Gateway, let the Worker produce a result, then start the Gateway. The result is delivered once.
4. Repeat a delivery with the same message id. One result is stored.

Expected:

- No lost result.
- No duplicate result.
- Worker session resumes by conversation key.
- Delivery state is truthful.

### 8. Acceptance command

```bash
make check
make accept
```

`make accept` runs the full journey against a real Gateway and Worker with the mock provider. It captures command output in `STATUS.md`.

## Phase 0 data

Gateway tables:

```
workspace, user, workspace_member
worker, agent
channel, channel_member
message, delivery
```

Worker tables:

```
session, inbox, outbox
```

No `chat`, `thread`, `memory`, `skill` or `artifact` table is required in Phase 0. The schema may reserve those migrations but must not expose the features.

## Phase 0 API subset

Client:

```
POST /v1/auth/login
POST /v1/auth/logout
GET  /v1/me
POST /v1/workspaces
GET  /v1/workspaces/{workspace}/channels
POST /v1/workspaces/{workspace}/channels
POST /v1/channels/{channel}/messages
GET  /v1/channels/{channel}/messages
GET  /v1/workspaces/{workspace}/workers
GET  /v1/workspaces/{workspace}/agents
POST /v1/workspaces/{workspace}/invites
DELETE /v1/invites/{code}
```

Invite:

```
GET  /v1/invites/{code}
POST /v1/invites/{code}/redeem
```

Worker:

```
POST /v1/worker/heartbeat
GET  /v1/worker/inbox?after=...
POST /v1/worker/inbox/{message}/ack
POST /v1/worker/messages
GET  /v1/worker/agents
PUT  /v1/worker/inventory
GET  /v1/worker/ws
```

Realtime:

```
GET /v1/ws?after=<workspace-seq>
```

## Phase 0 acceptance criteria

- [ ] A clean checkout runs `make check` without errors.
- [ ] First-run setup creates one Workspace and one owner.
- [ ] Login, logout and role checks work.
- [ ] An invite is one-time and expires.
- [ ] `goldenbee-worker join` joins with one command and writes `0600` credentials.
- [ ] A Worker appears online and goes offline after missed heartbeats.
- [ ] A Worker loads a provider file and one Agent.
- [ ] Provider inventory shows account, Models, health and digest without secrets.
- [ ] A member creates a public Channel and sends a message.
- [ ] A second browser session sees the message live.
- [ ] `@assistant` routes to one Worker and Agent.
- [ ] The Agent replies with a result message.
- [ ] Gateway restart preserves Workspace, Channel, messages and delivery.
- [ ] Worker restart preserves Session, inbox and outbox.
- [ ] A result produced while the Gateway is down is delivered once after reconnect.
- [ ] Duplicate delivery stores one result.
- [ ] `STATUS.md` records the commands and results.

## Phase 0 risks

| Risk | Mitigation |
| --- | --- |
| Minara provider license | Confirm relicensing before copying; otherwise reimplement |
| WebSocket-only assumptions creep in | HTTP inbox and history tests must pass with WS disabled |
| Agent execution needs too much scope | Phase 0 Agent is one model turn; tools start in Phase 2 |
| Auth becomes a token shortcut | Real users and cookies from ticket 02 |
| Delivery duplicates | Message-id dedupe test in ticket 06 and 08 |
| Worker state grows unbounded | Bounded inbox/outbox retention in ticket 08 |

## Definition of done

Phase 0 is done when a new operator can run the documented journey from a clean checkout, without reading source, and the acceptance command proves it. No feature from Phase 1 is required to make Phase 0 usable.
