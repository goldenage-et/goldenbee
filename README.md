# Goldenbee

Self-hosted, Slack-like agent workspace.

Goldenbee gives a team one place for Channels, 1:1 Chats, Threads and private
Side chats. Agents run on Workers on their own machines, use their own files,
tools, MCP servers and provider keys, and send results back as messages.

**Status:** pre-alpha. Phase 0 is in progress. The Gateway and Worker are not
yet runnable from this repository. The product specification, architecture,
protocol and schemas are available now.

## Why

Most agent tools are either a generic harness with no product surface, or a
monolith that cannot run agents on separate machines. Goldenbee separates the
two cleanly:

- **Gateway** is the full product: users, Workspaces, Channels, Chats, Threads,
  messages, Delivery, Worker registry, invites, shared memory and shared skills.
- **Worker** is an autonomous runtime on a machine: Agents, Sessions, workspace,
  tools, MCP, skills, local memory and provider configuration.
- **`gateway-sdk`** builds Gateway clients. The web UI is the first client.
- **`worker-core`** builds a Goldenbee Worker.

The Gateway owns what was said. The Worker owns what was done.

There is no Gateway-to-Gateway connection. A Worker connects outbound to one
Gateway over HTTPS and WebSocket. A dropped link never stops admitted work.

## Architecture

```text
Web client ──HTTP/WebSocket──> Gateway ──HTTP/WebSocket──> Worker(s)
                                  │                           │
                                  ├── Workspaces              ├── Agents
                                  ├── Users and auth          ├── Sessions
                                  ├── Channels and Chats      ├── File workspace
                                  ├── Threads and Side chats  ├── Tools and MCP
                                  ├── Messages and Delivery   ├── Skills and memory
                                  ├── Shared memory/skills    └── Provider JSON
                                  └── Worker registry
```

## Documentation

Start here:

| Document | Owns |
| --- | --- |
| [PRODUCT.md](PRODUCT.md) | Users, conversation types, product scope, phases |
| [GLOSSARY.md](GLOSSARY.md) | Canonical vocabulary and forbidden terms |
| [ARCHITECTURE.md](ARCHITECTURE.md) | Components, state ownership, flows, persistence |
| [DECISIONS.md](DECISIONS.md) | Durable architecture decisions |
| [PHASE-0.md](PHASE-0.md) | First runnable product slice |
| [docs/protocol.md](docs/protocol.md) | HTTP and WebSocket protocol |
| [docs/README.md](docs/README.md) | Documentation index |
| [schema/](schema/) | Worker, Provider and Message schemas |

## Phase 0

Phase 0 is one usable journey:

1. Start the Gateway.
2. Create a Workspace and owner.
3. Generate a one-time Worker invite in the web UI.
4. Join a Worker with one command.
5. Load a provider file and one Agent.
6. Create a public Channel and mention the Agent.
7. Receive a result message.
8. Restart either side without losing or duplicating the result.

See [PHASE-0.md](PHASE-0.md) for the exact acceptance journey. Commands in that
document describe the target and are not yet available.

## Development

```bash
make setup
make check
make dev
```

`make check` runs Rust format, Clippy and tests, TypeScript typecheck, Biome,
Bun tests, the web build, and the schema and documentation link checks.

`make dev` runs the Gateway on `127.0.0.1:8787` and the web shell on
`127.0.0.1:5173`. The web shell proxies `/health` to the Gateway.

The Gateway and Worker surfaces are a skeleton at this stage. Phase 0 behavior
arrives in the numbered tickets described in [PHASE-0.md](PHASE-0.md).

## Provider

Provider configuration is Worker-owned. A Worker points to a provider JSON file.
The same file may be shared by many Workers. Credentials are environment or file
references, never raw keys in a shared file.

The provider implementation is derived from Minara AI, used with permission of
the copyright owner and licensed under Apache-2.0. See [NOTICE](NOTICE).

## Contributing

Read [CONTRIBUTING.md](CONTRIBUTING.md) before opening a pull request. The
project uses Apache-2.0, DCO sign-off, and the Contributor Covenant.

External contributions are welcome after Phase 0 acceptance. Before then, open
an issue first so the change can be scoped against the phase gate.

## Security

Do not open a public issue for a vulnerability. See [SECURITY.md](SECURITY.md).

Phase 0 shell execution is trusted-local, not an OS sandbox. VPN is optional
defense-in-depth, not authentication. TLS and per-Worker credentials are
required.

## License

Apache-2.0. See [LICENSE](LICENSE) and [NOTICE](NOTICE).
