# Contributing

Goldenbee is pre-alpha. Phase 0 is the first runnable product slice. Read
[PHASE-0.md](PHASE-0.md) and [DECISIONS.md](DECISIONS.md) before changing
behavior.

## Before you start

- Open an issue before a non-trivial pull request.
- Until Phase 0 acceptance passes, external pull requests are limited to
  documentation, schemas, tests and small fixes.
- For a security issue, follow [SECURITY.md](SECURITY.md). Do not open a public
  issue.

## Development

```bash
make setup
make check
make dev
```

`make check` runs Rust format, Clippy, Rust tests, TypeScript typecheck, Biome,
Bun tests, the web build, and the schema and documentation link checks.

`make dev` runs the Gateway on `127.0.0.1:8787` and the web shell on
`127.0.0.1:5173`.

The Gateway and Worker behavior is still a Phase 0 skeleton. `make accept` is
added by the Phase 0 acceptance ticket.

## Contribution license

Contributions are accepted under the Apache License, Version 2.0. By submitting
a pull request you agree to license your contribution under that license.

The project uses the Developer Certificate of Origin (DCO), not a CLA. Sign off
every commit:

```bash
git commit -s
```

The sign-off certifies that you have the right to submit the contribution under
the project license.

## Standards

- One concept, one name. Follow [GLOSSARY.md](GLOSSARY.md).
- Do not introduce `site`, `branch`, `bot`, `task`, `dm`, `peer`,
  `runtime profile`, `team`, `master` or `subworker` as product concepts.
- `Chat` is the 1:1 conversation entity. It is not a Channel.
- The Gateway owns messages. The Worker owns Sessions.
- HTTP is truth. WebSocket is an accelerator.
- No Gateway-to-Gateway connection.
- Add an ADR in [DECISIONS.md](DECISIONS.md) for an irreversible architecture
  decision.
- Update the document that owns a behavior in the same change as the code.
- No secrets, provider keys, credentials or local state in a commit.
- No generated files edited by hand.
- No compatibility shims for retired concepts. Rename, migrate and delete.

## Tests

- Observe external behavior through a public seam.
- Do not assert private module layout or call order.
- Add a regression test for every bug fix.
- The primary acceptance seam is a real Gateway, a real Worker and a mock
  provider over HTTP and WebSocket.
- `make check` must pass before review.
- No real provider keys in CI.

## Pull requests

Use Conventional Commits. Keep one logical change per commit. A pull request
must include:

- what changed and why;
- the test or acceptance evidence;
- security impact;
- documentation updates;
- vocabulary impact.

## Code of conduct

Participation is governed by [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md).
