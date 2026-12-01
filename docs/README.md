# Goldenbee documentation

Start with the product definition and the Phase 0 gate.

| Document | Owns |
| --- | --- |
| [PRODUCT.md](../PRODUCT.md) | Users, Workspaces, Channels, Chats, Threads, Side chats, Workers, Agents, phases |
| [GLOSSARY.md](../GLOSSARY.md) | Canonical vocabulary and forbidden terms |
| [ARCHITECTURE.md](../ARCHITECTURE.md) | Components, state ownership, flows, persistence, testing seams |
| [DECISIONS.md](../DECISIONS.md) | Durable architecture decisions |
| [PHASE-0.md](../PHASE-0.md) | First runnable product slice and acceptance journey |
| [protocol.md](protocol.md) | HTTP and WebSocket protocol |
| [schema/](../schema/) | Worker, Provider and Message schemas |
| [SECURITY.md](../SECURITY.md) | Vulnerability reporting and trust boundaries |
| [CONTRIBUTING.md](../CONTRIBUTING.md) | Development, DCO and contribution rules |
| [SUPPORT.md](../SUPPORT.md) | Where to ask and what to include |
| [CHANGELOG.md](../CHANGELOG.md) | Released and unreleased changes |

## Documentation rules

- One document owns each topic.
- Product terms come from `GLOSSARY.md`.
- A behavior change updates the owning document in the same change.
- No claim without a command and captured evidence.
- No marketing claims, customer logos or benchmark claims.
- No duplicate protocol definitions outside `docs/protocol.md` and `schema/`.

## Phase documents

Phase 0 is the current gate. Later phases add:

1. Private Channels, Threads, 1:1 Chats, Agent↔Agent Chat, Side chat.
2. File tools, shell, MCP, skills, memory and artifacts.
3. Full provider matrix, Worker install, Gateway backup, search and audit.
4. Plugin backend and plugin UI.
