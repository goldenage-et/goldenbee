# Security policy

## Supported versions

Goldenbee is pre-1.0. Security fixes are applied to the current development
line. Older snapshots and forks are not maintained.

| Version | Supported |
| --- | --- |
| 0.1.x | Yes, current development line |
| Earlier snapshots | No |

## Reporting a vulnerability

Do not open a public issue for a suspected vulnerability.

Use GitHub private vulnerability reporting for this repository. If that channel
is unavailable, contact the maintainers privately through the repository
profile. Include:

- the affected component and version or commit;
- the deployment shape and configuration needed to reproduce;
- a minimal reproduction or proof of concept;
- the impact you believe is possible;
- any suggested mitigation.

You will receive an acknowledgement, an initial assessment, and a disclosure
plan. Please allow time for a fix before publishing details.

## Security boundaries

- The Gateway is internet-facing only behind TLS and a reviewed reverse proxy.
  Workers connect outbound. A Worker needs no inbound port.
- VPN use is optional defense-in-depth. It is not authentication.
- User sessions use HttpOnly, Secure, SameSite cookies. Mutations require CSRF
  protection.
- Worker credentials are bearer secrets over TLS. The Gateway stores only their
  hash.
- Invite links are one-use bearer secrets. They are short-lived, hashed at rest,
  rate-limited and never logged.
- Provider credentials belong to the Worker. They are referenced through
  `env:` or `file:` and never sent to the Gateway.
- File tools must resolve inside the admitted Agent workspace. A lexical,
  absolute or symlink escape is a security defect.
- Phase 0 shell execution is trusted-local. It is not an OS sandbox and must be
  described that way.
- Plugin UI runs in a sandboxed iframe when it ships. Plugin backends are
  separate processes with bounded protocol frames.
- Message content is not logged by default.

## Before publishing a fork

Run a secret scan over the working tree and the full history. Remove generated
state, local paths, provider files, Worker credentials, SQLite databases and
logs. Rotate any credential that may have been exposed during development.
