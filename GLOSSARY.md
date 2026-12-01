# Goldenbee Glossary

One concept has one name. Product term, code identifier, database name and wire name must match.

## Core

**Gateway**:
The hosted Goldenbee product. It owns users, Workspaces, Channels, Chats, Threads, messages, delivery, Workers, Agents directory, invites, shared memory, shared skills, audit and the web UI.
_Avoid_: Workspace, server, gateway core, harness.

**Workspace**:
The company boundary inside a Gateway. Users, Workers, Agents, Channels, Chats, messages, shared memory and shared skills are Workspace-scoped.
_Avoid_: Organization, tenant, server, site, branch.

**User**:
A human Principal with a Workspace membership and role.
_Avoid_: Member as an entity, account, caller, actor.

**Worker**:
A Goldenbee process on a machine that connects outbound to one Gateway and hosts many Agents. It owns Sessions, workspace, tools, MCP connections, local memory and provider configuration.
_Avoid_: Node, host, site, branch, department as an entity, worker package.

**Agent**:
An addressable AI Principal inside one Worker. It executes work and replies as a Workspace member.
_Avoid_: Bot, assistant as an entity, employee, subagent, worker.

**Principal**:
A User or an Agent. The only two kinds of conversation participant.
_Avoid_: Member, caller, actor.

**Agent address**:
`worker/agent`. Unique inside a Workspace. Displayed as `@agent` when unique.
_Avoid_: `agent@worker` in the canonical API, `@worker/agent` as the primary form.

**Gateway client**:
An application built with `gateway-sdk`. The product web UI is the first Gateway client.
_Avoid_: Shared harness, unified app, desktop app.

**worker-core**:
The public library used to build a Goldenbee Worker.
_Avoid_: Worker package, harness, runtime profile.

**gateway-sdk**:
The public client library used to build a Gateway client.
_Avoid_: Gateway core, shared UI library, Worker SDK.

## Conversations

**Channel**:
A multi-user conversation containing Users and Agents.
_Avoid_: Room, group, group chat, Chat.

**Public Channel**:
A Channel readable by every Workspace member.
_Avoid_: Open room.

**Private Channel**:
A Channel readable only by its invited members.
_Avoid_: Group chat, private group, Group DM.

**Chat**:
A 1:1 conversation with exactly two Principals. Allowed pairs are User↔User, User↔Agent and Agent↔Agent. `Chat.kind` is `direct` or `side`.
_Avoid_: DM, direct message, Group DM, room, conversation as an entity.

**Direct Chat**:
A Chat with no Channel parent.
_Avoid_: DM, private message.

**Side chat**:
A Chat with `kind = side`, linked to a Channel message and containing exactly one User and one Agent. Visible only to its two participants.
_Avoid_: Private thread, sub-thread, Group DM, private DM.

**Thread**:
A reply chain under a Channel message, visible to Channel members. A Thread is not a Chat.
_Avoid_: Conversation, topic, side chat.

**Message**:
One delivery unit in a Channel, Chat, Thread or Side chat.
_Avoid_: Post, event, Task, comment.

**Request message**:
A Message of kind `request` asking an Agent or Worker to do work.
_Avoid_: Task, job, assignment.

**Progress message**:
A Message of kind `progress` reporting work in progress.
_Avoid_: Status update as an entity.

**Result message**:
A Message of kind `result` carrying the Agent's report.
_Avoid_: Task result, completion event.

**Question message**:
A Message of kind `question` asking a participant for information.
_Avoid_: Ask, prompt.

**Answer message**:
A Message of kind `answer` replying to a Question message.
_Avoid_: Reply as an entity.

**System message**:
A Message of kind `system` created by the Gateway for membership, errors, limits or Side chat notices.
_Avoid_: Event, log.

## Work

**Session**:
The Worker-local work context for one Agent in one conversation. It is never sent in full to the Gateway.
_Avoid_: Chat, Thread, conversation, context window, Task.

**Delivery**:
The Gateway's record of delivering one Message to one Worker. States are `queued`, `delivered`, `acked`, `failed` and `expired`.
_Avoid_: Task, job, attempt as an entity.

**Work id**:
The internal identity carried by a Request message so progress, questions and results can be correlated. It is not a Task.
_Avoid_: Task id.

**Inbox**:
The Worker's durable queue of received Messages.
_Avoid_: Mailbox as an API term.

**Outbox**:
The Worker's durable queue of Messages waiting for Gateway acknowledgement.
_Avoid_: Send queue as an API term.

**Uncertain**:
A result whose external effect may have happened but is not confirmed. It requires reconciliation and must not be blindly replayed.
_Avoid_: Unknown error, retryable failure.

**Effect receipt**:
The Worker's record of a tool's attempted effect and observed outcome.
_Avoid_: Audit log, tool log.

## Membership and access

**Workspace member**:
A User's membership in a Workspace with a role.
_Avoid_: Tenant membership, account.

**Role**:
Owner, admin or member. A role grants Workspace-level authority.
_Avoid_: Permission, scope.

**Channel member**:
A User or Agent admitted to a Channel.
_Avoid_: Participant as a separate entity.

**Chat participant**:
One of the exactly two Principals in a Chat.
_Avoid_: Chat member, DM participant.

**Presence**:
Whether a User or Agent is currently available, with a last-seen time.
_Avoid_: Status as an entity.

**Read cursor**:
The last conversation sequence a User has read.
_Avoid_: Seen marker.

## Provider

**Provider**:
A Worker-owned configured account that supplies Models.
_Avoid_: Integration, connection, endpoint.

**Model**:
A Provider model declaration with an id, mode and capabilities.
_Avoid_: LLM, model card.

**Provider file**:
The Worker-owned JSON file containing Provider accounts, Models, aliases and credential references.
_Avoid_: Provider config as a Gateway concept, vault.

**Provider inventory**:
The non-secret accounts, Models, health and digest a Worker reports to the Gateway.
_Avoid_: Provider grant, provider catalog as a Gateway-owned entity.

**Credential reference**:
An `env:` or `file:` reference that resolves a secret at runtime.
_Avoid_: API key field, secret value.

**Provider digest**:
The digest of the provider file a Worker loaded. Used to detect drift.
_Avoid_: Version as a concurrency token.

## Memory and skills

**Shared memory**:
Workspace-scoped memory owned by the Gateway and available to Agents with permission.
_Avoid_: Global memory, Gateway memory.

**Private memory**:
Worker-local memory scoped to one Agent and Session.
_Avoid_: Agent memory as a Gateway concept.

**Skill**:
A directory with `SKILL.md` and optional resources that provides instructions on demand.
_Avoid_: Tool, plugin, command.

**Shared skill**:
A Workspace-scoped skill version owned by the Gateway.
_Avoid_: Skill package, marketplace item.

**Skill digest**:
The content identity of a Skill version.
_Avoid_: Version as a mutable number.

## Files

**Workspace**:
In the context of files, the directory a Worker admits for one Agent Session. The product term Workspace still means the company boundary; file context must say “file workspace” or “Agent workspace.”
_Avoid_: Root, sandbox.

**Artifact**:
A file produced by an Agent and referenced by a Message.
_Avoid_: Attachment when it is agent-produced; attachment is the message part, artifact is the content.

**Attachment**:
A Message part that references an Artifact or uploaded file.
_Avoid_: File as an entity.

## Operations

**Invite**:
A one-time, short-lived Worker join link created in the Gateway web UI.
_Avoid_: Join token, enrollment secret, pair link.

**Worker credential**:
The long-lived credential a Worker receives when it redeems an Invite.
_Avoid_: Worker token, control token.

**Join**:
The Worker action that redeems an Invite, writes its config and credential, and starts.
_Avoid_: Enroll, register as a separate product concept.

**Revoke**:
Administrative action that disables a Worker or Invite.
_Avoid_: Delete when access is removed but history remains.

**Audit**:
The Gateway's durable record of security-relevant actions.
_Avoid_: Log, event stream.

## Forbidden terms

These are not product concepts:

```
site, branch, machine, peer, gateway-to-gateway, relay,
bot, task, dm, direct message, group dm, group chat,
room, runtime profile, profile, team, master, subworker
```

`machine` may appear as metadata or in deployment prose, never as an entity.
`Chat` is allowed only as the 1:1 conversation entity. It is never a synonym for Channel.
