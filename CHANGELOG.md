# Changelog

All notable changes to this project are documented here.

The format follows Keep a Changelog. The project uses semantic versioning once
it reaches a runnable release.

## [Unreleased]

### Added

- Rust workspace, Gateway health endpoint, Worker CLI shell, TypeScript Gateway
  SDK and React web shell.
- Shadcn UI kit and Tailwind theme for the web shell.
- Make targets for setup, checks, development and documentation validation.
- Product definition for the Slack-like agent workspace.
- Glossary, architecture, decisions and Phase 0 specification.
- HTTP and WebSocket protocol draft.
- Worker, provider and message JSON schemas.
- Apache-2.0 license, NOTICE, security policy, contribution guide and code of
  conduct.
- Local schema and documentation link checks.

### Changed

- Goldenbee is positioned as one full product, not a generic agent harness.
- `Chat` replaces `DM` as the 1:1 conversation entity.
- Worker provider configuration is Worker-owned and shareable.
- Gateway-to-Gateway connections are out of scope.

## [0.1.0] - Unreleased

Phase 0 is not released. This section will be completed when the Phase 0
acceptance journey passes.
