# Goldenbee Protocol v1

**Status:** Phase 0 definition
**Transport:** HTTPS + WebSocket
**Encoding:** JSON, UTF-8
**Version:** `/v1`

## 1. Principles

1. HTTP is the source of truth.
2. WebSocket is an accelerator for live updates.
3. A dropped WebSocket never loses a message and never stops Worker execution.
4. Every mutating request is idempotent.
5. A Worker connects outbound. The Gateway never dials a Worker.
6. There is no Gateway-to-Gateway protocol.
7. A message is the delivery unit. There is no Task resource.

## 2. Conventions

- JSON field names are `snake_case`.
- Paths use plural nouns.
- IDs are prefixed strings: `ws_`, `usr_`, `wkr_`, `agt_`, `chn_`, `cht_`, `thr_`, `msg_`, `dlv_`, `ses_`, `inv_`, `prv_`, `mdl_`, `art_`, `evt_`, `work_`.
- Timestamps are RFC 3339 UTC on the wire.
- Durations are integer milliseconds, suffixed `_ms`.
- Sizes are integer bytes.
- Money is never a float. Provider pricing uses numbers only in config; stored cost uses integer micros.
- Cursors are opaque strings. Do not parse them.
- Sequence numbers are integers and increase within their scope.

### Error envelope

Every non-2xx response uses:

```json
{
  "error": {
    "code": "channel.not_found",
    "message": "Channel not found",
    "details": {},
    "request_id": "req_..."
  }
}
```

`code` is stable. `message` is human-readable. `details` is optional and never contains a secret. `request_id` is present on every response.

### Idempotency

Mutating `POST` requests accept:

```
Idempotency-Key: <opaque string, 1-200 chars>
```

- Same key and same request digest returns the original result.
- Same key and a different digest returns `409 idempotency.conflict`.
- A missing key on a mutation is allowed only for endpoints documented as naturally idempotent.

### Pagination

```
GET ...?after=<cursor>&limit=<1..100>
```

Response:

```json
{
  "items": [],
  "next_cursor": "opaque-or-null"
}
```

Cursor ordering is stable for the conversation or collection.

## 3. Authentication

### User

```
POST /v1/auth/login
POST /v1/auth/logout
GET  /v1/me
```

Login accepts email and password. Success sets an HttpOnly, Secure, SameSite=Lax session cookie. Mutations using the cookie also require:

```
X-CSRF-Token: <token from /v1/me or a meta tag>
```

Failure codes:

- `auth.invalid_credentials`
- `auth.session_expired`
- `auth.csrf_invalid`
- `auth.forbidden`

### Worker

A Worker joins with an Invite. The Invite is public but one-use.

```
GET  /v1/invites/{code}
POST /v1/invites/{code}/redeem
```

`GET` returns Workspace identity and expiry without redeeming. `POST` returns the Worker credential exactly once.

After join, the Worker sends:

```
Authorization: Bearer <worker-credential>
```

on every Worker API request and on the Worker WebSocket upgrade.

Worker credential errors:

- `worker.credential_invalid`
- `worker.revoked`
- `worker.disabled`

## 4. Resources

### Workspaces and users

```
GET   /v1/workspaces
POST  /v1/workspaces
GET   /v1/workspaces/{workspace}
PATCH /v1/workspaces/{workspace}
GET   /v1/workspaces/{workspace}/users
POST  /v1/workspaces/{workspace}/users
PATCH /v1/workspaces/{workspace}/users/{user}
```

A Workspace is the tenant boundary. Phase 0 runs one Workspace.

### Invites

Admin only:

```
GET    /v1/workspaces/{workspace}/invites
POST   /v1/workspaces/{workspace}/invites
DELETE /v1/invites/{code}
```

Create body:

```json
{
  "worker_name": "engineering-lab",
  "expires_in": "1h"
}
```

Response:

```json
{
  "code": "inv_...",
  "url": "https://gateway.example.com/join/9f2c...",
  "expires_at": "2026-12-01T13:00:00Z"
}
```

The raw URL is returned once. The Gateway stores only its hash.

Public:

```
GET  /v1/invites/{code}
POST /v1/invites/{code}/redeem
```

Redeem body:

```json
{
  "name": "engineering-lab",
  "version": "0.1.0",
  "protocol": 1
}
```

Redeem response:

```json
{
  "workspace_id": "ws_...",
  "worker_id": "wkr_...",
  "credential": "wsec_...",
  "gateway_ws": "wss://gateway.example.com/v1/worker/ws"
}
```

### Workers and Agents

```
GET   /v1/workspaces/{workspace}/workers
GET   /v1/workspaces/{workspace}/workers/{worker}
PATCH /v1/workspaces/{workspace}/workers/{worker}
POST  /v1/workspaces/{workspace}/workers/{worker}/revoke
GET   /v1/workspaces/{workspace}/agents
GET   /v1/workspaces/{workspace}/agents/{address}
```

Worker view:

```json
{
  "id": "wkr_...",
  "name": "engineering-lab",
  "state": "online",
  "last_seen_at": "2026-12-01T12:00:00Z",
  "version": "0.1.0",
  "agents": [
    {
      "name": "assistant",
      "address": "engineering-lab/assistant",
      "state": "idle"
    }
  ],
  "provider_digest": "sha256:...",
  "providers": [
    {
      "account": "openai-main",
      "ok": true,
      "models": 3
    }
  ]
}
```

No provider secret appears here.

### Channels

```
GET  /v1/workspaces/{workspace}/channels
POST /v1/workspaces/{workspace}/channels
GET  /v1/channels/{channel}
PATCH /v1/channels/{channel}
POST /v1/channels/{channel}/members
DELETE /v1/channels/{channel}/members/{principal}
GET  /v1/channels/{channel}/messages
POST /v1/channels/{channel}/messages
```

Create body:

```json
{
  "name": "general",
  "visibility": "public"
}
```

`visibility`: `public` or `private`.

Message send:

```json
{
  "parts": [
    { "type": "text", "format": "markdown", "text": "@assistant hello" }
  ],
  "reply_to": null,
  "recipients": ["engineering-lab/assistant"]
}
```

Server resolves mentions and explicit recipients. A message may address zero, one or many Agents.

### Chats

A Chat is exactly two Principals. There is no Group chat.

```
GET  /v1/workspaces/{workspace}/chats
POST /v1/workspaces/{workspace}/chats
GET  /v1/chats/{chat}
GET  /v1/chats/{chat}/messages
POST /v1/chats/{chat}/messages
```

Create body:

```json
{
  "principal": "engineering-lab/assistant"
}
```

The caller is the other Principal. A pair is unique per Workspace.

`Chat.kind` is `direct` or `side`. A direct Chat has no parent. A side Chat is created from a Channel message:

```
POST /v1/channels/{channel}/messages/{message}/side-chats
```

Side chat body:

```json
{
  "agent": "engineering-lab/assistant"
}
```

Rules:

- Exactly one User and one Agent.
- No third participant.
- Channel members see a system notice, not content.
- For a group, create a private Channel.

### Threads

```
POST /v1/channels/{channel}/messages/{message}/thread
GET  /v1/threads/{thread}
GET  /v1/threads/{thread}/messages
POST /v1/threads/{thread}/messages
```

Thread creation is idempotent per parent message. Thread messages support the same body as Channel messages.

Thread visibility is the Channel's visibility. A Thread is not a Chat.

### Messages

```
GET   /v1/messages/{message}
PATCH /v1/messages/{message}
DELETE /v1/messages/{message}
GET   /v1/messages/{message}/deliveries
```

Message kinds:

```
request | progress | result | question | answer | system
```

Work correlation:

- A `request` message carries `work_id`.
- `progress`, `question`, `answer` and `result` messages may carry the same `work_id`.
- `work_id` is internal. It is not a Task.

Message body follows `schema/message.schema.json`.

### Delivery

Delivery is read-only to clients:

```
GET /v1/messages/{message}/deliveries
```

Delivery states:

```
queued -> delivered -> acked
   |          |
   +-> failed +-> expired
```

A delivery is per addressed Worker. A Channel message to two Agents creates two Delivery rows.

### Artifacts

Phase 2:

```
POST /v1/worker/artifacts
GET  /v1/artifacts/{artifact}
GET  /v1/artifacts/{artifact}/content
```

Artifacts are content-addressed and access-checked through the conversation.

## 5. Worker API

All Worker endpoints require the Worker bearer credential.

```
POST /v1/worker/heartbeat
PUT  /v1/worker/inventory
GET  /v1/worker/inbox?after=<cursor>&limit=<n>
POST /v1/worker/inbox/{message}/ack
POST /v1/worker/messages
GET  /v1/worker/agents
GET  /v1/worker/ws
```

### Heartbeat

```json
{
  "state": "online",
  "version": "0.1.0",
  "active_sessions": 2,
  "max_sessions": 8
}
```

The Gateway marks a Worker offline after missed heartbeats. Offline does not delete its Agents.

### Inventory

```json
{
  "agents": [
    {
      "name": "assistant",
      "description": "General assistant",
      "tools": ["read_file", "write_file"],
      "skills": ["rust"],
      "mcp": ["github"],
      "models": ["openai-main/gpt-5"]
    }
  ],
  "provider_digest": "sha256:...",
  "providers": [
    {
      "account": "openai-main",
      "ok": true,
      "models": 3
    }
  ]
}
```

No secret appears in inventory.

### Inbox

`GET /v1/worker/inbox?after=<message-cursor>&limit=50`

```json
{
  "items": [
    {
      "message": { "...": "Message envelope" },
      "delivery_id": "dlv_...",
      "conversation": { "kind": "channel", "id": "chn_..." },
      "session_key": "ws_.../channel/chn_.../agent/engineering-lab/assistant",
      "context": {
        "messages": [],
        "shared_memory": [],
        "shared_skills": [],
        "workspace": "assistant/channel/chn_..."
      }
    }
  ],
  "next_cursor": "opaque-or-null"
}
```

Ack after the Worker has durably stored the inbox item:

```
POST /v1/worker/inbox/{message}/ack
```

Ack is idempotent. A duplicate ack returns success.

### Worker sends a message

```
POST /v1/worker/messages
```

```json
{
  "kind": "result",
  "conversation_kind": "channel",
  "conversation_id": "chn_...",
  "work_id": "work_...",
  "parts": [
    { "type": "text", "format": "markdown", "text": "Done." }
  ]
}
```

The Gateway assigns `id`, `seq` and `created_at`, stores the message, and returns it. The Worker writes this request to its outbox before sending and retries until acknowledged.

### Worker WebSocket

`GET /v1/worker/ws` upgrades with the Worker bearer credential.

Push-only events from the Gateway:

```json
{ "type": "message.deliver", "data": { "message_id": "msg_...", "delivery_id": "dlv_..." } }
{ "type": "message.cancel", "data": { "message_id": "msg_...", "work_id": "work_..." } }
{ "type": "worker.revoke", "data": { "reason": "revoked" } }
```

The Worker must still pull the inbox. A push that is missed is recovered by the HTTP inbox.

## 6. Client WebSocket

```
GET /v1/ws
```

Authenticated by the user session cookie. Live events only.

Event envelope:

```json
{
  "id": "evt_...",
  "seq": 42,
  "type": "message.created",
  "workspace_id": "ws_...",
  "created_at": "2026-12-01T12:00:00Z",
  "data": {}
}
```

Client event types:

```
message.created
message.updated
message.deleted
delivery.updated
presence.changed
worker.updated
channel.updated
chat.created
thread.created
side_chat.opened
notification.created
```

Reconnect rule:

- WebSocket is not the source of truth.
- On reconnect, the SDK refetches conversations and messages with the last known cursor.
- The server may replay live events, but correctness never depends on it.

## 7. Delivery semantics

1. The Gateway stores the message before creating Delivery rows.
2. Delivery is created per addressed Worker.
3. The Gateway pushes over WebSocket and also exposes the inbox over HTTP.
4. The Worker persists inbox before ack.
5. The Worker acks the delivery.
6. The Worker executes and writes result messages to its outbox.
7. The Worker retries outbox messages until the Gateway acknowledges.
8. Duplicate message id is a no-op.
9. Same message id with different content is a conflict.
10. A Worker crash after an effect starts is reported as `uncertain`.

At-least-once delivery. No exactly-once claim.

## 8. Message kinds

| Kind | Sender | Purpose |
| --- | --- | --- |
| `request` | User or Agent | Ask for work |
| `progress` | Worker/Agent | Report work in progress |
| `result` | Worker/Agent | Final report |
| `question` | Worker/Agent | Ask for information |
| `answer` | User or Agent | Answer a question |
| `system` | Gateway | Membership, limits, errors, Side chat notice |

A result message is the report. The full Session and tool trace stay on the Worker.

## 9. Presence and states

Worker:

```
online | offline | disabled | revoked
```

Agent:

```
idle | working | waiting | offline
```

Delivery:

```
queued | delivered | acked | failed | expired
```

Message work state:

```
queued | working | waiting | completed | failed | cancelled | uncertain
```

Presence is advisory. A missed heartbeat marks offline; it does not cancel work.

## 10. Status codes

| Status | Meaning |
| --- | --- |
| 200 | Success |
| 201 | Created |
| 202 | Accepted for asynchronous delivery |
| 204 | No content |
| 400 | Invalid request |
| 401 | Missing or invalid authentication |
| 403 | Authenticated but forbidden |
| 404 | Not found or not visible |
| 409 | Conflict or idempotency mismatch |
| 422 | Valid JSON but invalid field value |
| 429 | Rate limited |
| 500 | Internal error |
| 503 | Unavailable or draining |

## 11. Versioning

- URL version is `/v1`.
- Wire schemas are under `schema/`.
- Additive fields are allowed within v1.
- A breaking change requires `/v2` or a schema version bump.
- Removed concepts are deleted, not aliased.

## 12. Examples

### Join a Worker

```bash
goldenbee-worker join https://gateway.example.com/join/9f2c...
```

### Send a request in a Channel

```http
POST /v1/channels/chn_.../messages
Idempotency-Key: 4b1d...
Content-Type: application/json

{
  "parts": [
    { "type": "text", "format": "markdown", "text": "@assistant summarise the release notes" }
  ]
}
```

### Return a result

```http
POST /v1/worker/messages
Authorization: Bearer wsec_...
Idempotency-Key: work_...:result
Content-Type: application/json

{
  "kind": "result",
  "conversation_kind": "channel",
  "conversation_id": "chn_...",
  "work_id": "work_...",
  "parts": [
    { "type": "text", "format": "markdown", "text": "Release notes summary: ..." }
  ]
}
```

### Open a Side chat

```http
POST /v1/channels/chn_.../messages/msg_.../side-chats
Content-Type: application/json

{
  "agent": "engineering-lab/assistant"
}
```
