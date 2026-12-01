# Goldenbee Product

**Status:** Phase 0 definition
**Product:** Self-hosted, Slack-like agent workspace
**License:** Apache-2.0

## What Goldenbee is

Goldenbee is one place where people and AI Agents work together.

It is a hosted Gateway with Channels, 1:1 Chats, Threads and private Side chats. Agents run on Workers on their own machines, use their own files, tools, MCP servers and provider keys, and send results back as messages.

Goldenbee is a product, not a generic agent harness. It does not exist so other products can build a harness on top of it. `worker-core` builds a Goldenbee Worker. `gateway-sdk` builds a Gateway client. The Gateway is the full product.

## Users

| User | Job |
| --- | --- |
| Owner | Owns the Workspace, users, roles and installation |
| Admin | Manages users, Workers, invites, Channels, Chats and audit |
| Member | Talks to people and Agents, reads what they are allowed to read |
| Worker operator | Installs and runs a Worker on a machine |
| Agent | Executes work on a Worker and replies as a member |
| Plugin author | Extends a Worker with tools and a UI, later |

A human is a User. An Agent is not a User. Both are Principals in a conversation.

## Workspace

A Workspace is the company boundary.

- One Gateway may host one or more Workspaces.
- Phase 0 runs one Workspace.
- Users belong to a Workspace through membership and a role.
- Workers belong to exactly one Workspace.
- Channels, Chats, Threads, messages, shared memory and shared skills are Workspace-scoped.
- Agent addresses are unique inside a Workspace.
- There is no site, branch or machine entity.

## Conversations

### Channel

A Channel is the multi-user conversation.

- Public: any Workspace member may join and read.
- Private: only invited members may read.
- Members may be Users or Agents.
- Agents respond only when mentioned, assigned or explicitly invited.
- Channel messages have a Workspace sequence.

### Chat

A Chat is a 1:1 conversation.

- Exactly two Principals.
- Allowed pairs: User↔User, User↔Agent, Agent↔Agent.
- No third participant.
- No Group chat.
- For a group, use a private Channel.
- `Chat.kind` is `direct` or `side`.

### Thread

A Thread is a reply chain under a Channel message.

- Visible to Channel members.
- Not a Chat.
- Has its own ordered messages.
- An Agent mentioned in a Thread receives Thread context, not the whole Channel.

### Side chat

A Side chat is a `Chat` with `kind = side` linked to a Channel message.

- Exactly one User and one Agent.
- Visible only to its two participants.
- The Channel sees a system line that a Side chat was opened, not its content.
- Cannot gain a third participant.
- If more people are needed, move to a private Channel.

## Worker and Agent

A Worker is the department. An Agent is the employee.

- A Worker runs on a machine chosen by its operator.
- A Worker connects outbound to the Gateway over HTTPS and WebSocket.
- A Worker needs no inbound port and may sit behind NAT.
- A Worker exposes many Agents.
- An Agent belongs to one Worker and one Workspace.
- An Agent address is `worker/agent`; `@agent` is a shortcut when unique.
- A Worker owns its Sessions, workspace, tools, MCP connections, local memory and provider configuration.
- The Gateway owns what was said; the Worker owns what was done.

A Worker is not a package registry. A Worker is not a remote Gateway. There is no Gateway-to-Gateway connection.

## Provider and Model

Provider configuration belongs to the Worker.

- A Worker reads a provider JSON file.
- The file may be shared by many Workers.
- Credentials are environment or file references, not raw keys in the shared file.
- The Minara provider implementation supplies adapters, descriptors and model construction.
- The Gateway displays provider inventory and health read-only.
- The Gateway never receives provider credentials.

## Memory and Skills

Two tiers:

| Tier | Owner | Content |
| --- | --- | --- |
| Shared | Gateway | Workspace memory and shared skill catalog |
| Private | Worker | Session and Agent-local memory, skill cache |

Shared context may be attached to a request or fetched by the Worker. If the Gateway is unavailable, the Worker continues with the last snapshot and reports degraded context.

A Skill is instructions and resources. It never grants a tool. `allowed-tools` is validated against tools already bound to the Agent.

## Delivery and Sessions

A message is the delivery unit. Work is not a Task.

- Message kinds: `request`, `progress`, `result`, `question`, `answer`, `system`.
- The Gateway creates one Delivery per addressed Worker.
- Delivery is at-least-once with message-id deduplication.
- The Worker persists inbox before acknowledgement and outbox before sending.
- The Worker keeps working when the Gateway link drops.
- Results queue and flush on reconnect.
- A Worker Session is keyed by Workspace, conversation and Agent.
- The full Session and tool trace stay on the Worker. The Gateway receives the result message.
- An uncertain effect is reported as uncertain. It is never blindly replayed.

## Authentication

- Users have local accounts in Phase 0.
- Passwords use Argon2id. Sessions use secure cookies.
- Roles: owner, admin, member.
- Workers enroll with a one-time invite link and then use a Worker credential.
- Invite links are created in the web UI, one-use and short-lived.
- A Worker joins with one command: `goldenbee-worker join <link>`.
- VPN is optional defense-in-depth, not authentication.
- TLS is required.

## Surfaces

Primary web navigation:

```
Channels
Chats
Threads
Side chats
Agents
Workers
Search
Settings
```

Admin surfaces:

```
Users and roles
Invites
Workers
Provider inventory
Audit
Backup
```

## Product principles

1. One concept, one name.
2. Gateway owns what was said. Worker owns what was done.
3. HTTP is truth. WebSocket is an accelerator.
4. A dropped link never kills admitted work.
5. Every mutating operation is idempotent.
6. A Worker continues when the Gateway is gone.
7. Credentials stay with the Worker.
8. Group privacy is a private Channel, never a Group chat.
9. No feature without an acceptance journey.
10. Remove retired concepts; do not alias them.

## Non-goals

- Generic agent harness for third-party products.
- Gateway-to-Gateway peering.
- Task boards, Task status or Task assignment.
- Bot as a separate entity.
- Site, branch or machine grouping.
- Group chat.
- Worker package registry, OCI distribution or marketplace.
- Central provider credential custody.
- OS sandboxing in Phase 0.
- Desktop, mobile, TUI.
- Knowledge/RAG, library, speech, routines, external channel integrations and webhooks.

## Phase map

| Phase | Product result |
| --- | --- |
| 0 | Workspace, login, invite/join, public Channel, one Agent reply, restart safety |
| 1 | Private Channels, Threads, 1:1 Chats, Agent↔Agent Chat, Side chat, presence and unread |
| 2 | File tools, shell, MCP, skills, local and shared memory, artifacts |
| 3 | Full provider matrix, Worker install/doctor, Gateway backup, search and audit |
| 4 | Plugin backend and plugin UI |

Every phase is independently runnable and usable. No phase starts before the previous phase gate passes.

## Success

A new operator can install the Gateway, create a Workspace, invite a Worker from another machine with one link, join it with one command, configure a provider file, and talk to an Agent in a public Channel. Restarting either process does not lose the result.

## Evidence

Product claims require a command and captured output. `STATUS.md` records both. Documentation does not claim behavior that the acceptance journey has not demonstrated.
