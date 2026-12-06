# VeiSpace — Protocol design draft

**Status: v0 design, not frozen or interoperable.** This document specifies required behavior and proposed mechanisms. Field IDs, signature inputs, algorithms, epoch IDs, discovery addresses and compatibility transitions must be registered before protocol v1. The accompanying CDDL is illustrative only; it is not sufficient to implement a secure parser or independent peer.

## 1. Version model and normative language

Protocol major/minor, suite ID, object format, Loro encoding, backup format and library API versions are separate. A minor update may add safely ignorable optional fields; any new mandatory semantics require explicit critical-feature handling or a major version. A designated-admin Space upgrade is a signed sequential revision, not a local setting; compatibility windows and exceptional forks must be specified at G6/G2. Unknown mandatory features, unsupported suites, invalid encodings and incompatible Loro data block affected publication/import; preserve local state and unknown optional bytes where required for integrity. Application profile/schema versions are opaque to core. Never silently downgrade security/privacy. Bind protocol versions, suite and message domain into authenticated transcript.

## 2. Encoding and cryptographic boundaries

Use deterministic CBOR per RFC 8949, integer field IDs, CDDL per RFC 8610. Proposed restrictive profile: shortest integer/length forms, definite lengths, unique map keys, deterministic key ordering, no floats/tags unless explicitly allowed, UTF-8 validation for text, strict field types and length bounds. Reject noncanonical signed data instead of accepting alternative encodings. Keep authenticated bytes intact for forwarding. Unknown optional fields are only optional under the registered schema; never strip them from a signature transcript or silently reinterpret them. Avoid JSON/Base64 on the wire; Loro and chunk bytes are native byte strings.

Proposed envelope layers: minimal outer routing metadata (format, suite, opaque locator and ciphertext), encrypted inner message (operation kind, scope, author, epoch, causal refs, payload), signed canonical body with domain-separated signature transcript. Precise sign/encrypt order, AAD, signature input and context binding require G1. Membership/auth proofs must be verifiable by intended authorized recipients, including newly admitted devices; root and discovery descriptors may need a separate bootstrap format. Do not expose plaintext display names, app metadata, membership lists or plaintext hashes to arbitrary DHT nodes. Size/timing/routing metadata leakage remains possible.

## 3. Logical message catalog

The following type names are stable design vocabulary, not assigned numeric wire IDs. A device never trusts a peer's self-asserted permissions.

| Message | Required content / authorization |
|---|---|
| IdentityDescriptor | Stable user identity, root public keys, format, root proof |
| DeviceAuthorize | User, auth epoch, new device keys, delegation parents, author proof, signature |
| DeviceRevoke | Target, scope (DeviceOnly/Cascade), causal context, issuer proof |
| RootReset | New identity auth epoch and initial device, root proof, causal reset context |
| ContactCard | Root identity and public encryption/signing descriptor, authenticated contact/discovery info |
| Invitation / JoinRequest | Invitation ID, Space/profile, target or generic capability, validity, replay protection, proof; no epoch secret |
| SecurityRevision | Space, administrative generation, revision number, predecessor hash, operation (admit/remove/role/leave/delete/upgrade/rekey/transfer), target, designated author and proof |
| AdminRecovery | Space, current Owner root proof, referenced authority state, fresh device, new generation, recovery context; exact continuity proof TBD |
| EpochTransition / KeyEnvelope | Accepted security revision, epoch ID, authorized recipients, encrypted key packages, designated issuer proof |
| SpaceGenesis / CatalogOp | Space/profile, lifecycle identity, display metadata reference, author and genesis or role proof |
| DocCreate / DocDelete / DocMetadata | Scope, document ID/incarnation, causal context, author, metadata where applicable |
| DocUpdate / DocSnapshot | Scope and document/incarnation, Loro format, causal coverage/frontier, object ref, author proof |
| AttachmentCreate / Delete | Attachment ID, object ref or tombstone, metadata and role proof |
| ObjectManifest | Object kind, scope/epoch, size, compression, ordered ciphertext hashes/manifest children, author auth and signature |
| ReplicaAdvertisement | Logical object, manifest locator, chunk record ranges, publisher proof; no authority to alter object |
| StreamHead / StreamEntry | Device stream, sequence, predecessor/coverage, referenced message/object IDs, signature |
| SyncSummary / FetchRequest / FetchResponse | Authenticated peer, current known frontiers or missing object IDs, bounded batches, same ciphertext over direct/DHT |
| Ack / Checkpoint | Device, scope, durable covered frontier and object set; checkpoint proof and pruning boundary |
| RecoveryRecord | Root-encrypted identity backup metadata, membership/discovery refs, necessary available keys, writer proof and freshness context |
| Presence | Authorized ephemeral activity/cursor data, expiry, no durable semantics |

Logical IDs should be collision-resistant, stable and domain-separated (G1). A document ID is never reused after deletion; Loro actor/peer IDs must be unique across devices and restore incarnations. Security operations use causal references, not wall-clock order, and cannot be accepted before required authorization parents are validated. Dedup by authenticated message/object ID; replay must not reapply operations or revive old authority.

## 4. Veilid physical transport

The documented DHT limit is 32,768 bytes per subkey and 1,048,576 bytes per record including schema; schema allocates at most 1,024 subkeys and is immutable after creation [R1-R3]. The key is derived from owner key and schema (verify exact pinned version including any encryption parameter). Owner-only DFLT records and predeclared delegate SMPL ranges are single-writer per subkey. A changing membership cannot modify an existing schema. Do not use DHT write order/sequence numbers as application security consensus. Do not use a public known private writer key: signatures cannot prevent a malicious write from making such a slot unavailable.

Proposed abstraction:

```
RecordLocator = (opaque record key, optional transport-open parameters, subkey)
RecordRange = (opaque record key, first subkey, count, optional parameters)
LogicalObjectId != RecordLocator
```

- Each device owns transport writer credentials for its streams and replica records. Never share private writer keys among devices. Store ciphertext and signed application records; transport writer may differ from original content author on repair.
- Large objects span record ranges. Use exact encoded size accounting, including schema and transport-required application wrappers. Test boundary writes against pinned Veilid. Avoid allocating maximum subkey count unnecessarily. Direct transfer uses same authenticated manifests/chunks, not a separate trust path.
- Shared discovery must find all relevant device streams and valid replica advertisements, including new devices/users, across membership epochs and partitions. Immutable schema means a fixed root-owned record cannot be dynamically assigned new writers. Stable root recovery entry has the same issue. Do not implement as one multiwriter JSON head. G3/G4 must specify stable bootstrap, append-only/epoch-linked directory, independently authorized writer discovery, repair, revocation, head rollback/equivocation and bounds. If no valid solution exists within Veilid constraints, escalate trade-off rather than introduce a mandatory server or shared secret.
- Watch/notify is advisory. Periodic pulls and retry repair are required. DHT absence is not evidence that an operation never existed. Track known frontier high-water marks; reject known rollback, report unknown freshness. Verify no reliance on overlapping active peers for ordinary exchange.

### 4.1 Candidate discovery design to evaluate (not approved)

Root/genesis-signed immutable descriptor points to initial device/Space directory. A device publishes its own immutable/countered directory entries and signed links to subsequent authorized writer records; the recipient starts from known signed heads, traverses links and validates security revision chain and identity authorization graph. Every link carries the new writer's public identity and locator; redundant copies advertised through remaining known writers. This is feasible only if a fresh phrase-only device can locate an entry that still leads to current writers without relying on retired/unavailable writers, and stale peers cannot suppress updates indefinitely. Immutable bootstrap records and chaining alone do not prove this. Explore available deterministic-record and delegation primitives in pinned Veilid; explicitly test all-devices-lost, root reset, sequential writer churn and revoked bootstrap writer. G3/G4 must settle this, including whether a distinct restricted discovery credential can satisfy the no-shared-writer-key rule. Do not adopt a public writable anchor or store root private key on daily devices.

## 5. Immutable encrypted object pipeline

1. Serialize Loro updates/snapshots in native bytes or accept raw attachment bytes. Enforce original-size limit and context. Determine object format and suite.
2. Compress losslessly when reduction is meaningful (proposed low Zstd level; choose thresholds after profiling). Do not compress attacker-controlled input together with unrelated secrets. Unknown formats may be evaluated with bounded work. Store original and encoded lengths in encrypted authenticated manifest.
3. Let `L = MAX_SUBKEY_VALUE - exact_worst_case_chunk_framing`. Fixed encoded plaintext chunks of L bytes, except last; format version fixes L. AEAD overhead, nonce or derivation and any length fields included. No arbitrary 24 KiB cap. Max record packing uses actual schema plus encoded subkey data, not a guaranteed count. Example only: if overhead were 64 bytes, L=32,704 and a 5 MiB encoded object needs 161 chunks; actual format may differ. Never assume 1 MiB per subkey.
4. Use reviewed object/epoch key derivation and unique per-key nonce scheme; bind chunk index, total/length, object context and format into authentication. Avoid circular dependency between ciphertext-hash object ID and AAD: use pre-encryption random object context/ID or finalized independent context, then derive manifest ID from final authenticated bytes. Exact construction G1. Never choose deterministic encryption merely to enable dedup. Reuse an already encrypted identical object in same Space/epoch where verified local identity permits, not cross-Space dedup or plaintext-derived public locators.
5. Manifest stores ordered ciphertext hashes, lengths, format, original size, compression and child manifests if needed. Signature authenticates manifest, not every chunk. Encrypt manifest metadata; bootstrap must authenticate decrypted manifest against expected object ID and author. Chunk hash verifies ciphertext reference; AEAD verifies context. Hierarchical manifest bounded depth and total entries; reject cycles/duplicates where invalid.
6. Publish chunk ranges then manifest/stream advertisement, retry idempotently; partial publication is pending. Fetch missing chunks concurrently within budgets, verify each and checkpoint progress. Validate complete object before visible import or successful attachment completion. Atomic local catalog commit and ACK afterward.
7. On repair, republish exact authenticated bytes from eligible local replica into that device's records. Maintain independent locator proof. Do not create a new logical content operation or new epoch simply to repair old ciphertext. Avoid announcing removed/unneeded objects unless required by checkpoint policy.

## 6. Sync protocol state machine (proposed)

```
Discover known roots and writer locators
  -> retrieve identity / membership / upgrade frontier
  -> validate sequential Space authority, identity proofs and accepted epoch
  -> exchange checkpoint and per-document Loro frontier summaries
  -> fetch missing catalog / security / document / attachment objects
  -> verify, persist, import, ACK
  -> reauthorize local outbox and publish via DHT
  -> direct optimization + repair and checkpoint maintenance
```

This is an iterative loop, not a strict global barrier. Independently ready objects/Spaces can proceed; security prerequisites must precede visible import/publication. DHT publication must occur even if a direct peer received bytes. Track dependency gaps and request alternative replicas. Queue unknown dependencies without blindly trusting/failing permanent. Bound orphan/staging memory and retry counts; do not evict committed user work. Loro import/export uses pinned API and native version vectors/frontiers [R5]; merge is order-independent for supported valid operation sets and causal dependencies, not an authorization system.

### 6.1 Offline outbox and authority

Before publishing, synchronize available security information, verify device authorization, current role, target lifecycle and compatible epoch. If allowed, wrap pending update with current author proof and encrypt under current epoch. If Read-only, removed, revoked, stale past compaction or uncertain, do not blindly publish; retain local recovery copy or pending state. Pending changes may be reapplied as new edits only through authorized transactions. Network partitions make unknown revocation inherently possible; design rejects known invalid operations and converges after reconciliation. Explicitly decide treatment of concurrent already-published content and revocation at G2; do not promise every stale write is rejectable globally without potentially discarding legitimate concurrent work.

### 6.1a Administrative revisions and recovery (required semantics; wire details G2)

A Space has one Owner user and one designated administrative device. Genesis establishes generation and first revision; ordinary administrative operations extend a single signed predecessor chain. A revision carries an authenticated generation identifier, sequence, predecessor digest, issuer device, operation and scope. Authority changes bind successor user/device, and planned transfer requires authenticated successor proof. A root-authorized emergency takeover establishes a new generation only for a still-current Owner; it cannot reassert transferred ownership. Exact recovery locators, predecessor/generation proofs, replay protection, transfer acceptance and exceptional-fork resolution remain design gates. An unresolved fork blocks dependent admin mutations and new key distribution, not local document commits. No DHT write ordering, timestamps or mere numeric counter establishes authority.

Device authorization remains separate; an identity revocation may be accepted before shared epoch rekey. When an affected epoch is known compromised, block new publication pending an admin revision, preserve edits locally, and expose pending rekey. Existing stale/offline recipients may still possess prior keys. Direct/DHT transport never grants authority. A targeted invitation must be preauthorized by the admin before asynchronous acceptance; a new arbitrary device cannot mint a membership revision or bypass rekey.

### 6.2 Checkpoint and 30-day policy

Checkpoint references verified recoverable document snapshots, Loro frontiers, catalog/lifecycle state, security frontier, live attachment IDs and acknowledged coverage. Keep sufficient causal history and tombstones at least through the 30-day retention horizon and until required eligible-device ACKs/snapshot recoverability conditions hold. Exclude devices known offline beyond 30 days from blocking GC; timestamps are liveness heuristics, never authorization. Exact clock/skew/unknown-device and retention floor semantics G5. Do not drop security tombstones solely because 30 days passed; a compacted authenticated baseline must still reject pre-checkpoint resurrection and rollback. Validate shallow snapshots against concurrent old operations. If an eligible replica lacks dependencies, retain until recoverable checkpoint or explicitly degrade. Stale returning devices rebuild from available checkpoint, retaining local recovery copies. Mandatory pruning is part of the initial replication release: after durable validated checkpoint and required dependency/ACK conditions, reclaim obsolete local history and unreachable objects, and stop repair/republish of superseded DHT content. Network eviction is best effort, not guaranteed erasure. If safe pruning is blocked, report retention pressure and throttle growth rather than silently deleting dependencies or unsent edits. Physical erasure of remote replicas cannot be guaranteed.

### 6.3 Deletion and compaction

Document delete is authenticated lifecycle operation and wins concurrent edits. Reject writes to deleted incarnation; no ID reuse. Space deletion is designated-admin-authorized, distinct from self-leave, and must have explicit precedence in reducer. Attachments are explicitly deleted; app is responsible for dangling references. GC journal marks only unreachable chunks/manifests after checkpoint eligibility; crash between mark/sweep must not delete live data. Underlying identical ciphertext can be shared only while retained objects depend on it. Repair priority is for currently required data; no indefinite retention guarantee.

## 7. Acknowledgment, limits and compatibility

ACK identifies exact durable coverage (not simply network receipt), signed by currently authorized device. Validate monotonic coverage against known frontiers; membership changes alter expected ACK set. Report unknown/incomplete status if discovery is incomplete. Read users may ACK, republish verified existing content and contribute network resources without authoring new edits. Protect decoder from large lengths, deep maps/manifests, duplicate map keys, decompression expansion and unbounded dependency traversal; enforce quotas without silently truncating accepted logical data. Unknown optional fields retained if reserialized; unknown critical field causes explicit incompatibility. Security records are never interpreted through app-defined schemas.

## 8. Required freeze artifacts before v1

Registered numeric message and field IDs; exact canonical CBOR profile and rejection rules; CDDL per message; ID derivations, signature transcripts, key schedule and suite registry; identity causal reducer and Space administrative chain/epoch state machine; discovery record schema and locators; chunk and manifest layout/limits; checkpoint and ACK rules; invitation/acceptance protocol; version transitions; golden positive/negative vectors (canonical bytes, hashes, signatures, ciphertext, merge results). Publish fixtures only after review; no fabricated vectors. See open gates G1-G6 and test cases.
