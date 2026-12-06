# VeiSpace — System architecture

Status: approved architectural baseline; module layout, data structures and transaction internals are proposed. All network-facing features are gated by the open design decisions in [09-open-issues.md](09-open-issues.md).

## Context and trust boundaries

```mermaid
flowchart TD
  App[Consuming application: UI, schema, lifecycle] --> SDK[Language SDK]
  SDK --> Engine[Single-user collaboration engine]
  Engine --> Auth[Identity, membership, authorization]
  Engine --> Docs[Document and attachment services]
  Engine --> Sync[Thin application replication]
  Auth --> Crypto[Application crypto and key manager]
  Docs --> Loro[Loro adapter]
  Auth --> Store[Transactional local persistence]
  Docs --> Store
  Sync --> Store
  Sync --> Crypto
  Sync --> Transport[Veilid adapter]
  Store --> TS[Veilid TableStore / platform key store]
  Transport --> DHT[Public Veilid DHT: untrusted for app authority]
  Transport --> Native[Native watches, retries, rehydration]
```

Application -> SDK -> engine is the only supported mutation path. Untrusted peer/network input crosses a strict parse, authentication, authorization, dependency and size-validation boundary before becoming visible. Veilid transport signatures establish network-level record writers, not user roles. Local device and host app are trusted with plaintext under the chosen device security model. A device approved for a user can access all that user's currently authorized Spaces, including private profile state; app profile isolation is not a sandbox against malicious code authorized as that user.

## Components and ownership

| Component | Owns | Must not own |
|---|---|---|
| Engine lifecycle | Single identity, handles, lifecycle, budgets, cancellation, subscriptions | App UI or app business logic |
| Identity | Root identity, single identity admin, sequential registry, link/transfer/reset | Shared Space business data |
| Membership | Signed sequential membership revisions, single-admin designation, transfer/recovery, epoch transition policy | Loro membership maps as authority |
| Key manager | Veilid crypto adapter, key wrapping/rotation, secure local key handles, root recovery handling | Network routing identities as application identity |
| Space catalog | Immutable profile IDs, document/attachment indexes, replicated lifecycle and display metadata | Arbitrary content queries |
| Document service | Loro peer allocation, guarded transactions, import/export, frontiers, change events | Distributed transaction coordinator |
| Object service | Compression, encryption, immutable manifests, chunk packing, streaming reads, reference-safe low-level GC | App attachment reference semantics |
| Replication | Minimal outbox, dependencies, discovery, ACKs, native maintenance plus uncovered repair, compaction | Authorization policy decisions |
| Persistence | Durable atomic transaction boundary, crash recovery, staging and indexes, local recovery copies | Extra at-rest encryption scheme |
| Transport adapter | Veilid lifecycle, DHT get/set/watch/flush/inspect and native maintenance, default privacy | Plaintext content or permission authority |
| Diagnostics | Sanitized events, structured errors, local metrics and bounded logs | External telemetry |
| Bindings | API conversion, lifecycle adapters, async/cancellation and reactive subscriptions | Duplicate replication or crypto implementations |

Internal abstractions should model actual operations (get record, put own record, atomic store transaction, import/export Loro update, seal/open object). Do not build generalized providers or expose them as public extensibility. Test doubles simulate network loss and process crashes. Advanced Rust Loro access is confined to controlled transactions with no raw mutation escape hatch.

### Native-service composition (v0.3)

Prefer Veilid-native DHT transactions where verified suitable, deferred writes, watches, inspection, rehydration, TableStore transactions and ProtectedStore. Keep a thin adapter rather than duplicate caching, transport retry or network maintenance. Prefer Loro native import/export, frontiers, change subscriptions and shallow snapshots; a Loro catalog is a candidate for non-security metadata, subject to lifecycle validation. Flat manifests and bounded object indexes preferred; no generalized object graph. Use standard TAR archive and generated Flutter Rust Bridge bindings. These dependency choices are implementation preferences pending G0-G6 evidence, not claimed production capabilities.

## Data model

| Entity | Identity / fields | Authority and persistence |
|---|---|---|
| User | Stable user ID derived from canonical root public keys, root suite ID | Root-signed identity descriptor; exact identifier format G1 |
| Device | Distinct device ID, user ID, public keys, authorization epoch and registry proof | Signed authorization graph and revocation records; separate Veilid writer credentials |
| Private User Space | User-bound ID, profile/contact data, Space refs, key envelopes, security proofs | User’s authorized devices only; archive/bootstrap refs; no root secret or automatic recovery directory |
| Space | Random opaque ID, immutable app profile, display name, app metadata, lifecycle, membership genesis, Owner user, administrative device, generation, accepted revision, format/suite IDs | Signed genesis and sequential admin revisions; Loro-merged display/app metadata |
| Document | Opaque doc ID, Space ID, name/type/metadata, lifecycle incarnation, Loro format, frontiers | Signed create/delete; encrypted Loro state and changes; atomic local commits |
| Attachment | Opaque attachment ID, Space ID, metadata, original byte length, immutable object ID, lifecycle | Authenticated manifest + encrypted chunks; explicit deletion |
| Identity security operation | Designated identity admin, generation, predecessor, sequence, payload, signature | Validated sequential identity registry |
| Space security revision | Space, generation, sequence, predecessor digest, designated issuer, operation, signature | Validated sequential chain; explicit transfer/recovery and fork quarantine |
| Object | Signed manifest, encrypted chunks, suite/epoch, compression, original length, ordered ciphertext hashes | Immutable bytes; replicated under distinct device-owned DHT locators |
| Replica locator | Logical object ID + manifest location + chunk record/subkey mappings + writer proof | Signed advertisement; content independently verified; locator is not authority |
| Device stream | Writer ID, sequence, predecessor/checkpoint, references, signature | Per-device single-writer transport, append-like logical semantics |
| Acknowledgment | Receiver device, validated frontier/object set or compact digest, timestamp observation, signature | Signed after durable local persistence; not proof of future availability |
| Recovery copy | Local unpublished work, source doc/epoch/frontier, reason and original metadata | Not automatically published; app-visible recovery/export/delete |

SpaceRef and DocumentRef include enough scope to avoid identifier ambiguity. Reference resolution uses local catalog and current authorization, and never grants access. Do not follow a reference to an unjoined Space automatically. Attachment metadata and document content can point to references without library-managed graph semantics. Security records and application metadata are separate even if their logical updates are delivered together.

## State and persistence boundaries

Proposed TableStore logical keyspaces (implement as columns within a transactional database or equivalent journaled layout; validate actual atomic scope G5): `identity_public`, `device_secrets_ref`, `auth_ops`, `space_catalog`, `doc_state`, `doc_updates`, `attachment_catalog`, `manifests`, `chunks`, `outbox`, `inbox_staging`, `streams`, `locators`, `acks`, `checkpoints`, `recovery_copies`, `gc_journal`, `indexes`, `config`, `diagnostics`.

- Namespace by installation and active user. Persist versioned storage headers; never implicitly wipe data on upgrade or wrong key. Store key material using platform/Veilid protection where available. Root seed only in transient creation/recovery memory and user-held phrase; never standard archive.
- Document commit is serialized per document: verify local role and authorization, stage Loro edit, calculate update, atomically persist updated document state/update log and outbox item, then update in-memory visible state and notify. On error roll back/reload previous state. No network I/O in commit transaction. For large objects, persist staged bytes and manifest before atomically making catalog/outbox visible; interrupted stages are recoverable or garbage collectable.
- Received object: stage, verify manifest and chunk hashes, authenticated decrypt, bounded decompress, validate role/dependencies and document format, then atomically import and update relevant frontiers/indexes. ACK only after persistence. Data not yet fully verified is not visible as committed content. Lazy staging is not selective replication.
- On startup reconcile incomplete journals, load identity/security state, rebuild indexes if needed, restore queues, resume transfers, revalidate outbox, then attach. Crash-safe sequence allocation avoids writer/counter reuse. Recovered device uses fresh IDs and Loro peer IDs.
- Local recovery copies must survive a rebuild even if active document is replaced. Do not put an unauthorized edit into a shared snapshot or archive shared with other users. Export or app-assisted reapplication is explicit.

## Synchronization state

Use independent axes for engine connectivity, authorization freshness, object availability and publication progress; avoid a single enum pretending to capture all four. Public simplified states: local, pending, synchronized, degraded, plus structured errors; published and partial/full replication are precise diagnostics. A new edit can return a document to pending. Synchronized means all currently eligible known devices (excluding those beyond the 30-day horizon) acknowledged the particular frontier plus required live attachments; report set/observation time; unknown membership, missing dependencies or incomplete discovery must yield degraded or unknown, not a false green status. A new member expands the expected set. Published means DHT publication succeeded according to adapter criteria, not durable third-party storage.

Engine lifecycle: `Closed -> Opening -> ReadyOffline -> Connecting -> Syncing -> ReadyOnline`; `Paused` suppresses new sync work, not local access. Connectivity loss returns to ReadyOffline or Degraded. `Closing` persists intent and cancels/flushes only eligible work; restart restores outbox. State transitions may repeat. Do not conflate Veilid attached with current authorization or all data synchronized.

## Principal flows

### Local creation and edit
1. Open identity and engine (offline allowed after identity exists); create new private Space and initial Owner and administrative device locally if genesis creation is treated as local bootstrap (proposed; network-required administration applies to existing shared Spaces).
2. Create document in an app profile and persist metadata, Loro state and outbox. Local edits append Loro changes and update metadata indexes.
3. When network becomes available, retrieve available security operations and dependencies; validate local author's role and device. Encrypt under current resolved epoch and publish signed object/stream references; initial exchange is DHT-only.
4. Remote replica fetches missing data independently, authenticates/decrypts/imports, persists, notifies, ACKs. Repair missing objects from verified local bytes.

### Join and new device
1. Designated administrative device creates targeted invitation to known root identity or generic invitation request capability. Invitation contains no Space epoch key. Validate user/device proof on acceptance; generic acceptance requires designated administrator approval.
2. Designated administrator emits signed admission revision and rotates epoch. Distribute new key and necessary historical keys for live content only to authorized devices (key granularity can expose historical content; do not intentionally provide deleted content).
3. New device linking is at identity level, not a Space membership mutation. Designated identity administrator authorizes new device and securely transfers/advertises available membership refs/keys; sync Private User Space; fresh device stream and Loro peer IDs.
4. Full replication completes only after security state, live catalog, document states and attachments are available and persisted. Interrupted onboarding remains visible as pending/degraded. Targeted asynchronous acceptance requires the specific mailbox/key-distribution design at G3/G4; an Administrator need not be online at acceptance if the approved preauthorization workflow supports it.

### Removal and reconciliation
1. Designated administrator synchronizes available security records and signs the next remove/role-change revision. Own-device revocation requires the designated identity administrator; shared rekey requires the designated administrator. Validate the chain and identity proofs; apply role restrictions.
2. Generate fresh epoch for confidentiality-affecting transition, wrap to remaining authorized devices only, publish authenticated transition. If no eligible key issuer is available, mark rekey pending and suspend new shared publication rather than leak keys.
3. Ordinary Space security changes are sequential. Exceptional authority forks are quarantined; no automatic survivor or arbitrary branch selection. Recheck pending edits against accepted revision and device state; preserve blocked work locally. If rekey is pending, block publication under an affected revoked epoch.
4. Previously delivered content or keys are not erased; stale partitions may continue to disclose until they learn the change. Remove from local live view only per app-facing state and deletion policy.

### Long offline / restore
1. Compare last verified sync observation and checkpoint frontier to 30-day horizon. If stale beyond horizon, retain unpublished local copy and rebuild from available current checkpoint/updates; fetch full live attachments.
2. Avoid importing stale Loro changes across a pruned frontier unless dependency compatibility is demonstrated. Offer app-assisted recovery copy import as newly authorized edits, not replay of old authority.
3. Phrase reconstructs root; use archive or eligible surviving device for locators, keys and signed proofs. Root reset supersedes previous devices; issue new device credentials and reconstruct available Private User Space/shared memberships. A backup may be stale; validate against current available security state before publishing.

## Scheduling and resource budgets

Priority queues: (1) identity, membership, rekey, recovery; (2) discovery and pending changes; (3) snapshots and needed history; (4) replicated attachments, repair and maintenance. Fairly rotate Spaces and bound concurrency, bytes, memory and retries. Metered/low-power policy reduces nonurgent work; no permanent disabling of required full replication without an explicit paused/degraded state. Foreground operations take priority. Use Veilid lifecycle and network defaults; app bounds only its own synchronization work. Do not build a parallel public-network scheduler. Use Veilid default privacy behavior; surface unavailable routes. Presence deferred.

## Failure isolation and observability

Errors are scoped to operation/document/object/Space/engine. Veilid handles transport retries where suitable; application retries uncovered dependency/intent failures with bounded backoff. Authorization, invalid data and incompatible protocol fail closed; do not retry malicious data indefinitely. Local quota pauses affected work without silent deletion. Diagnostics capture counts/durations/bytes, no plaintext names, content, identifiers that unnecessarily identify users, secret material or invitation links. Redact exported reports; bound logs. No telemetry endpoint.
