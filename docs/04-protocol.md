# VeiSpace — Protocol design draft

**Status: v0 design, not frozen or interoperable.** This document specifies required behavior and proposed mechanisms. Field IDs, signature inputs, algorithms, epoch IDs, discovery addresses and compatibility transitions must be registered before protocol v1. The accompanying CDDL is illustrative only; it is not sufficient to implement a secure parser or independent peer.

## 1. Version model and normative language

Protocol major/minor, suite ID, object format, Loro encoding, backup format and library API versions are separate. A minor update may add safely ignorable optional fields; any new mandatory semantics require explicit critical-feature handling or a major version. A designated-admin Space upgrade is a signed sequential revision, not a local setting; compatibility windows and exceptional forks must be specified at G6/G2. Unknown mandatory features, unsupported suites, invalid encodings and incompatible Loro data block affected publication/import; preserve local state and unknown optional bytes where required for integrity. Application profile/schema versions are opaque to core. Never silently downgrade security/privacy. Bind protocol versions, suite and message domain into authenticated transcript.

## 2. Encoding and cryptographic boundaries

Use deterministic CBOR per RFC 8949, integer field IDs, CDDL per RFC 8610. Proposed restrictive profile: shortest integer/length forms, definite lengths, unique map keys, deterministic key ordering, no floats/tags unless explicitly allowed, UTF-8 validation for text, strict field types and length bounds. Reject noncanonical signed data instead of accepting alternative encodings. Keep authenticated bytes intact for forwarding. Unknown optional fields are only optional under the registered schema; never strip them from a signature transcript or silently reinterpret them. Avoid JSON/Base64 on the wire; Loro and chunk bytes are native byte strings.

Proposed envelope layers: minimal outer routing metadata (format, suite, opaque locator and ciphertext), encrypted inner message (operation kind, scope, author, epoch, causal refs, payload), signed canonical body with domain-separated signature transcript. Precise sign/encrypt order, AAD, signature input and context binding require G1. Membership/auth proofs must be verifiable by intended authorized recipients, including newly admitted devices; identity descriptors and invitation/backup-supplied locators need a bootstrap format. Do not expose plaintext display names, app metadata, membership lists or plaintext hashes to arbitrary DHT nodes. Size/timing/routing metadata leakage remains possible.

## 3. Logical message catalog

The following type names are stable design vocabulary, not assigned numeric wire IDs. A device never trusts a peer's self-asserted permissions.

| Message | Required content / authorization |
|---|---|
| IdentityDescriptor | Stable user identity, root public keys, format, root proof |
| IdentityRevision | User, generation, sequence, predecessor, operation (authorize/revoke/transfer), target keys and designated issuer proof |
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
| ObjectManifest | Object kind, scope/epoch, size, compression, ordered ciphertext hashes, author auth and signature |
| ReplicaAdvertisement | Logical object, manifest locator, chunk record ranges, publisher proof; no authority to alter object |
| StreamHead / StreamEntry | Device stream, sequence, predecessor/coverage, referenced message/object IDs, signature |
| SyncSummary / FetchRequest / FetchResponse | Authenticated peer, current known frontiers or missing object IDs, bounded batches, DHT-first; direct content transfer deferred |
| Ack / Checkpoint | Device, scope, durable covered frontier and object set; checkpoint proof and pruning boundary |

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
- Large objects span record ranges. Use exact encoded size accounting, including schema and transport-required application wrappers. Test boundary writes against pinned Veilid. Avoid allocating maximum subkey count unnecessarily. Direct content transfer is deferred; any later optimization must use same authenticated bytes and validation.
- Shared discovery must find all relevant device streams and valid replica advertisements, including new devices/users, across membership epochs and partitions. Immutable schema means a fixed root-owned record cannot be dynamically assigned new writers. Root-phrase-only recovery discovery is no longer required. Do not implement as one multiwriter JSON head. G3/G4 must specify bootstrap from known contacts/invites/devices/archives, append-only or revision-linked directory, independently authorized writer discovery, repair, revocation, head rollback/equivocation and bounds. If no valid solution exists within Veilid constraints, escalate trade-off rather than introduce a mandatory server or shared secret.
- Prefer native watches, inspection, refresh, rehydration and transport retry facilities; watch/notify remains advisory. Pull/repair only for uncovered application dependencies and gaps. DHT absence is not evidence that an operation never existed. Track known frontier high-water marks; reject known rollback, report unknown freshness. Verify no reliance on overlapping active peers for ordinary exchange.

### 4.1 Native DHT integration and discovery (design candidate, not frozen)

Prefer DFLT device-owned records and signed pointers from current identity and Space revisions. Bootstrap from a contact card, invitation, existing linked device, or archive containing known locators and authenticated authority proofs; no phrase-only discovery requirement. Registry and Space administrator changes must preserve discoverability for existing replicas and onboarding without immutable schema changes. Signed links and replica advertisements must survive normal writer churn while records are available. Test retired and unavailable writers, stale archive locators, competing administrative generations and missed watches. G3 still needs a concrete bounded discovery graph and independent replica-addressing protocol; no public writer secret or root key on daily devices.

Prefer native `watch_dht_values`, inspection, rehydration, deferred writes and flush if present in pinned Veilid. Verify precise semantics, platform support, visibility, cancellation and ownership in G0/G3. Evaluate `transact_dht_records` for related online admin writes if supported; never rely on it for application authority, global ordering, consensus or atomic visibility of arbitrary records. Persist signed revision and publication intent before submission. Security-sensitive writes must be revalidated and not delivered blindly from a native queue after known revocation. If queue cancellation/revalidation is unsupported, use suitable online-only submission or retain application gating; do not remove the durable outbox. Native write success may mean locally queued, not remotely published. ACKs are separate verified durable replica coverage. Retire obsolete local DHT maintenance using supported APIs; deletion does not guarantee remote erasure.

## 5. Immutable encrypted object pipeline

1. Serialize Loro updates/snapshots in native bytes or accept raw attachment bytes. Enforce original-size limit and context. Determine object format and suite.
2. Compress losslessly when reduction is meaningful (proposed low Zstd level; choose thresholds after profiling). Do not compress attacker-controlled input together with unrelated secrets. Unknown formats may be evaluated with bounded work. Store original and encoded lengths in encrypted authenticated manifest.
3. Let `L = MAX_SUBKEY_VALUE - exact_worst_case_chunk_framing`. Fixed encoded plaintext chunks of L bytes, except last; format version fixes L. AEAD overhead, nonce or derivation and any length fields included. No arbitrary 24 KiB cap. Max record packing uses actual schema plus encoded subkey data, not a guaranteed count. Example only: if overhead were 64 bytes, L=32,704 and a 5 MiB encoded object needs 161 chunks; actual format may differ. Never assume 1 MiB per subkey.
4. Use reviewed object/epoch key derivation and unique per-key nonce scheme; bind chunk index, total/length, object context and format into authentication. Avoid circular dependency between ciphertext-hash object ID and AAD: use pre-encryption random object context/ID or finalized independent context, then derive manifest ID from final authenticated bytes. Exact construction G1. Never choose deterministic encryption merely to enable dedup. Reuse an already encrypted identical object in same Space/epoch where verified local identity permits, not cross-Space dedup or plaintext-derived public locators.
5. Manifest stores ordered ciphertext hashes, lengths, format, original size and compression in a flat bounded structure. Child manifests only if validated size limits require them. Signature authenticates manifest, not every chunk. Encrypt manifest metadata; bootstrap must authenticate decrypted manifest against expected object ID and author. Chunk hash verifies ciphertext reference; AEAD verifies context. Bound flat manifest entry count; reject duplicates/overlaps where invalid. Any later hierarchy needs depth and cycle bounds.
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
  -> native Veilid maintenance + application repair gaps and checkpoint maintenance
```

This is an iterative loop, not a strict global barrier. Independently ready objects/Spaces can proceed; security prerequisites must precede visible import/publication. Initial content exchange is DHT-only. Track dependency gaps and request alternative replicas. Queue unknown dependencies without blindly trusting/failing permanent. Bound orphan/staging memory and retry counts; do not evict committed user work. Loro import/export uses pinned API and native version vectors/frontiers [R5]; merge is order-independent for supported valid operation sets and causal dependencies, not an authorization system.

### 6.1 Offline outbox and authority

Before publishing, synchronize available security information, verify device authorization, current role, target lifecycle and compatible epoch. If allowed, wrap pending update with current author proof and encrypt under current epoch. If Read-only, removed, revoked, stale past compaction or uncertain, do not blindly publish; retain local recovery copy or pending state. Pending changes may be reapplied as new edits only through authorized transactions. Network partitions make unknown revocation inherently possible; design rejects known invalid operations and converges after reconciliation. Explicitly decide treatment of concurrent already-published content and revocation at G2; do not promise every stale write is rejectable globally without potentially discarding legitimate concurrent work.

### 6.1a Administrative revisions and recovery (required semantics; wire details G2)

A Space has one Owner user and one designated administrative device. Genesis establishes generation and first revision; ordinary administrative operations extend a single signed predecessor chain. A revision carries an authenticated generation identifier, sequence, predecessor digest, issuer device, operation and scope. Authority changes bind successor user/device, and planned transfer requires authenticated successor proof. A root-authorized emergency takeover establishes a new generation only for a still-current Owner; it cannot reassert transferred ownership. Archive/device-supplied locators, predecessor/generation proofs, replay protection, transfer acceptance and exceptional-fork resolution remain design gates. An unresolved fork blocks dependent admin mutations and new key distribution, not local document commits. No DHT write ordering, timestamps or mere numeric counter establishes authority.

Identity device registry is separately sequential with one administrator; an identity revocation may be accepted before shared epoch rekey. When an affected epoch is known compromised, block new publication pending an admin revision, preserve edits locally, and expose pending rekey. Existing stale/offline recipients may still possess prior keys. DHT transport never grants authority. A targeted invitation must be preauthorized by the admin before asynchronous acceptance; a new arbitrary device cannot mint a membership revision or bypass rekey.

### 6.2 Checkpoint and 30-day policy

Checkpoint references verified recoverable document snapshots, Loro frontiers, catalog/lifecycle state, security frontier, live attachment IDs and acknowledged coverage. Keep sufficient causal history and tombstones at least through the 30-day retention horizon and until required eligible-device ACKs/snapshot recoverability conditions hold. Exclude devices known offline beyond 30 days from blocking GC; timestamps are liveness heuristics, never authorization. Exact clock/skew/unknown-device and retention floor semantics G5. Do not drop security tombstones solely because 30 days passed; a compacted authenticated baseline must still reject pre-checkpoint resurrection and rollback. Validate shallow snapshots against concurrent old operations. If an eligible replica lacks dependencies, retain until recoverable checkpoint or explicitly degrade. Stale returning devices rebuild from available checkpoint, retaining local recovery copies. Mandatory pruning is part of the initial replication release: after durable validated checkpoint and required dependency/ACK conditions, reclaim obsolete local history and unreachable objects, and stop repair/republish of superseded DHT content. Network eviction is best effort, not guaranteed erasure. If safe pruning is blocked, report retention pressure and throttle growth rather than silently deleting dependencies or unsent edits. Physical erasure of remote replicas cannot be guaranteed.

### 6.3 Deletion and compaction

Document delete is authenticated lifecycle operation and wins concurrent edits. Reject writes to deleted incarnation; no ID reuse. Space deletion is designated-admin-authorized, distinct from self-leave, and must have explicit precedence in reducer. Attachments are explicitly deleted; app is responsible for dangling references. GC journal marks only unreachable chunks/manifests after checkpoint eligibility; crash between mark/sweep must not delete live data. No cross-object chunk deduplication initially; whole-object reuse only while retained objects depend on it. Repair priority is for currently required data; no indefinite retention guarantee.

## 7. Acknowledgment, limits and compatibility

ACK identifies exact durable coverage (not simply network receipt), signed by currently authorized device. Validate monotonic coverage against known frontiers; membership changes alter expected ACK set. Report unknown/incomplete status if discovery is incomplete. Read users may ACK, republish verified existing content and contribute network resources without authoring new edits. Protect decoder from large lengths, deep maps/manifests, duplicate map keys, decompression expansion and unbounded dependency traversal; enforce quotas without silently truncating accepted logical data. Unknown optional fields retained if reserialized; unknown critical field causes explicit incompatibility. Security records are never interpreted through app-defined schemas.

## 8. Required freeze artifacts before v1

Registered numeric message and field IDs; exact canonical CBOR profile and rejection rules; CDDL per message; ID derivations, signature transcripts, key schedule and suite registry; sequential identity registry and Space administrative chain/epoch state machine; discovery record schema and locators; chunk and manifest layout/limits; checkpoint and ACK rules; invitation/acceptance protocol; version transitions; golden positive/negative vectors (canonical bytes, hashes, signatures, ciphertext, merge results). Publish fixtures only after review; no fabricated vectors. See open gates G1-G6 and test cases.

### Identity revocation transcript candidate for G1 review

The native fixture encodes one definite-length CBOR array with fields in this
order. It signs the complete byte sequence with Veilid VLD0.

| Position | Field | Fixture type |
|---:|---|---|
| 0 | Identity revision domain | Text `veispace.identity.revision` |
| 1 | Transcript version | Unsigned integer `1` |
| 2 | Suite label | Text `VLD0` |
| 3 | Identity scope | 32-byte string |
| 4 | Authority generation | Unsigned integer |
| 5 | Revision sequence | Unsigned integer |
| 6 | Predecessor digest | 32-byte string |
| 7 | Issuing device | 32-byte string |
| 8 | Operation discriminator | Unsigned integer `1` in the fixture |
| 9 | Revoked device | 32-byte string |

The array shape is a proposal for a signing transcript independent of the
outer envelope. The field values and discriminator are fixture values.
G1 review must approve identifier derivation, version and operation registry,
the complete transcript grammar, strict bounded canonical decoding, and
native/WASM verification vectors. The fixture uses an ephemeral Veilid
keypair and treats device IDs as opaque synthetic values. The future verifier
must resolve the issuer to the signing key in validated identity state.

G2 must validate the authorized issuer, current generation, sequence and
predecessor independently of successful signature verification. It must
deduplicate valid replay, quarantine forks, and persist the accepted state
before the shared publication check uses it. The fixture raw-byte signature
test exercises binding of the fields and rejection of altered bytes. The
fixture decoder caps input at 200 bytes, checks the shape, and compares the
canonical re-encoding with the input. It rejects a longer encoding of
version 1 even when Veilid verifies a signature produced over those exact
bytes. A production decoder still requires review.

The browser parity harness runs the same fixture source and checks the same
exact CBOR bytes. A public key and signature generated by the Linux fixture
provide a fixed cross-target verification input. The fixture issuer ID is
still an opaque synthetic value. The vector exercises the cryptographic
input and cannot establish the issuer's registry authority.
