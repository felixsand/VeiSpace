# VeiSpace — Architecture decision register

Baseline v0.2.0 | 51 numbered decisions (revised in place; see revision review) | 2026-12-06

Project naming: VeiSpace (approved 2026-12-06). The approved project name is unchanged in v0.2; architectural revisions are tracked in docs/11-revision-review.md.

Each entry preserves the accepted policy, motivation and main consequence. Concrete algorithm choices not yet finalized remain proposals. Later decisions refine earlier ones. ADR-038 is recorded as the accepted working direction after the user's conditional preference for simplicity, rather than a separate explicit yes to the final wording.

## Identity, collaboration and persistence

### ADR-001 — Offline horizon and preservation
**Decision:** Devices offline for more than 30 days rebuild from available snapshots and updates, without automatic loss of membership. Preserve unpublished edits as a local recovery copy by default; Discard requires explicit choice. **Why:** Bound retained history without silent data loss. **Consequence:** The horizon is a library policy, not a guarantee of DHT retention; rebase/recovery UI may be required.

### ADR-002 — Roles and single Space administrator
**Decision (v0.2 revision):** Exactly one Owner user per active Space, with exactly one designated administrative device. Owner devices inherit ReadWrite content capabilities, but only the designated device may issue membership, role, Space deletion, upgrade or shared epoch revisions. ReadWrite creates/edits/deletes content; Read reads and repairs. No field ACLs. The Owner cannot leave or downgrade without an effective ownership transfer. **Why:** Reduce ordinary authority conflicts without constraining collaboration. **Consequence:** Administrative availability depends on the designated device or recovery; see ADR-027.

### ADR-003 — Online administration, offline content
**Decision (v0.2 revision):** The designated administrative device requires Veilid connectivity and retrieval of available security state to administer a shared Space. No other member must be online for routine administration. Content remains offline-first on all authorized devices. **Why:** Reduce stale administration. **Consequence:** Connectivity is not proof of global freshness; if admin unavailable, routine membership changes wait or authority is recovered/transferred.

### ADR-004 — User-level device authorization
**Decision (v0.2 revision):** Existing trusted devices can link distinct devices, inheriting the user’s memberships and content permissions automatically, including Owner-user ReadWrite capabilities. Space administration is never inherited automatically; designation/transfer is explicit. No implicit cross-app access. **Consequence:** Identity delegation remains separate from Space administrative authority, with revocation handled under ADR-029/030.

### ADR-005 — Three recovery paths
**Decision:** Trusted device linking, root recovery phrase, and optional portable encrypted backup (identity, keys, memberships and local content). Recovered devices get new credentials and writer identities. **Why:** Recover across different loss scenarios. **Consequence:** A phrase restores identity, not guaranteed availability of data.

### ADR-006 — One profile, many documents per Space
**Decision:** Immutable application profile identifier per Space; multiple independent Loro documents and binary attachments, app-defined schemas. Space-wide permissions. **Why:** Reusable library without imposing app models. **Consequence:** No per-document or field permissions.

### ADR-007 — Full replication only
**Decision (v0.2 revision):** Every eligible device stores all live documents and attachments. No selective or on-demand-only replication mode. All eligible devices may repair authenticated existing objects. **Why:** Predictable complete offline access. **Consequence:** Bound attachment and total Space size; expose incomplete replicas and resource limitations.

### ADR-008 — Resource limits
**Decision (v0.2 revision):** Application-configurable limits within protocol ceilings: attachment original bytes maximum 5 MiB (5,242,880 bytes; apps may choose lower); other provisional default/ceiling pairs remain Loro document 2/10 MiB, live Space content 50/250 MiB, members 20/100, devices 50/250. No silent discard. **Why:** Limit network and mobile cost while keeping full replication. **Consequence:** Other ceilings are unvalidated; define size accounting and concurrent growth behavior before protocol freeze.

### ADR-009 — Hybrid post-quantum cryptography
**Decision:** Hybrid classical and PQ cryptography where supported on native and WASM, explicit suites, crypto agility, no silent downgrade, application E2EE independent of Veilid. Candidate: Ed25519 + ML-DSA-65, X25519 + ML-KEM-768, XChaCha20-Poly1305, HKDF-SHA-256, BLAKE3-256 and Argon2id for backups. **Why:** Long-term confidentiality and authentication. **Consequence:** Combiners, derivation, implementation and suite review remain gates.

### ADR-010 — Space epoch encryption
**Decision (v0.2 revision):** Hierarchical Space epoch keys; per-object/document/metadata derivations, separate Private User Space keys. Designated administrator issues shared epoch revisions and per-recipient key envelopes; rotate on new user admission, user removal, device revocation/root reset, compromise or manual rotation. No routine rotation for adding a trusted device or downgrade retaining read access. Existing historical ciphertext need not be rewritten. Retain keys necessary for live content and required history; new members receive keys needed for live content, with potential historical disclosure acknowledged. **Consequence:** When administrator unavailable after known revocation, block new publication under affected compromised epoch and show rekey pending; local editing continues. Exact key envelope/provisioning protocol remains G1/G2/G4.

### ADR-011 — Sequential Space security authority
**Decision (v0.2 revision):** Space membership and shared key changes are a signed chain of revisions issued by the designated device within an administrative generation. Each references its predecessor and scope, and must be validated against effective authority. No equal-Owner merge, automatic survivor, timestamp last-write-wins or rollback-both rule. Identity delegation and application content remain causal and independent. **Why:** Eliminate ordinary multiwriter membership conflicts. **Consequence:** Compromised/cloned admin, transfer or root recovery can still fork; quarantine unresolved authority and dependent publication/key release, preserve local edits, and define recovery and branch precedence at G2. Revocation cannot retract disclosures already made.

### ADR-012 — Reauthorize offline outbox
**Decision:** Revalidate pending changes against known membership/device state, re-encrypt with current epoch before publication; preserve changes locally when Read-only/removed, reject revoked-device publications, hold when uncertain. Apply 30-day rebuild rule. **Why:** Prevent stale permission use. **Consequence:** No instantaneous knowledge across partitions.

### ADR-013 — Hybrid DHT storage
**Decision:** Authenticated shared discovery, independent signed single-writer device streams and logically immutable encrypted objects. Ciphertext hashes, chunking, deduplication; all authorized devices may republish existing authenticated objects into their own replica records, without sharing writer private keys. **Why:** Avoid concurrent overwrites and enable offline exchange. **Consequence:** Discovery, locator and replica addressing algorithms are open.

### ADR-014 — Mandatory causal checkpointing and history pruning
**Decision (v0.2 revision):** Implement pruning in initial replication, not as optional optimization. Maintain recent history for the 30-day operational horizon, validated recoverable checkpoints and required acknowledgments; stale devices beyond horizon no longer block safe GC and may rebuild with unpublished edits preserved. Physically reclaim obsolete local application history, snapshots and unreachable chunks through supported storage operations; stop maintaining obsolete DHT records and allow network eviction. Preserve compact authenticated lifecycle/authority evidence, active data and pending work. **Consequence:** Causal dependencies, not elapsed time alone, establish safety. No remote or forensic erasure guarantee; G5 defines bounded retention, explicit degradation and recovery when safe checkpoint cannot yet be produced.

### ADR-015 — Veilid-only synchronization
**Decision (v0.2 revision):** Veilid DHT is mandatory for asynchronous exchange; Veilid direct peer transfer is an optimization using the same authenticated objects. DHT is temporary synchronization storage, not a backup or permanent archive. No second networking/data plane, separate storage peer service or mandatory external backend. Portable encrypted backups may be stored outside Veilid by users/apps. **Consequence:** Availability depends on surviving local replicas and available DHT records; explicit degradation, no permanence promise.

### ADR-016 — Automatic sync with lifecycle controls
**Decision:** Automatic start/resume, watch/retry/repair, persistent outbox; application controls pause/stop/manual sync and budgets. Foreground priority, best-effort background, no mandatory platform push service. **Why:** Mobile practicality. **Consequence:** Suspended applications cannot guarantee progress.

### ADR-017 — Platform-level local protection
**Decision:** Veilid TableStore on native and WASM; platform secure key storage where available. No additional application-layer encryption-at-rest system. E2EE network and portable encrypted backups mandatory. **Why:** Avoid solving device security separately. **Consequence:** Browser or unlocked-device compromise is outside guaranteed protection; prevent accidental auto-wipe on key failure.

### ADR-018 — App-controlled deletion
**Decision:** Authenticated replicated deletion, delete wins concurrent document edit; tombstones prevent resurrection; Designated administrative device deletes Space. Leave is distinct from shared deletion. Soft delete/recycle/undo belong to app. **Why:** Predictable shared deletion. **Consequence:** No remote physical erasure promise; garbage collect only safely.

### ADR-019 — Private User Space
**Decision:** Automatically managed encrypted private Space for all approved devices of one user; profile, contacts, membership/discovery refs and keys. Security-critical delegation/revocation records signed outside Loro-only authority; root-derived recovery entry, rekey on revocation. No root private key stored in Space. **Why:** Multi-device continuity. **Consequence:** Root recovery and dynamic discovery must work with absent root secrets on daily devices.

### ADR-020 — Contacts and invitations
**Decision:** Reusable cryptographic contact cards and Space invitation links/QR. Targeted authenticated invitation to known identity accepts without extra manual approval; generic link requires designated administrative device approval. Optional expiry/revocation, no direct Space key in link, no central directory. Contacts stored privately. **Why:** Simple yet controlled onboarding. **Consequence:** Asynchronous acceptance requires authenticated mailbox/discovery and anti-replay rules.

### ADR-021 — Hybrid document API
**Decision:** Common high-level cross-platform API; controlled native Loro functionality for Rust. All edits pass library permission, transaction, persistence and replication boundaries; reactive changes; Veilid internal. **Why:** Usability and advanced CRDT access. **Consequence:** No unguarded mutable raw Loro handle.

### ADR-022 — Application schema ownership
**Decision:** Library stores and syncs app-defined profile metadata/schema versions, preserves unknown data and may replicate unknown profiles. Applications decide compatibility, reader/writer requirements and migration. Library enforces only core protocol, crypto, replication and Loro format. **Why:** General-purpose library. **Consequence:** No library-imposed minimum app schema versions.

### ADR-023 — Hybrid metadata
**Decision:** Library-defined identifiers, display names for Space/document, profile ID, creation/lifecycle and format metadata. Mutable nonunique display names; app metadata (tags, description, type, color, schema, etc.) encrypted and Loro-merged; security records separately authenticated. **Why:** Common discovery plus extensibility. **Consequence:** Names not identifiers; security state not writable via metadata.

### ADR-024 — Layered sync status
**Decision:** Simple engine/Space/document state plus detailed transfer and per-device diagnostics on demand; reactive. States include local, pending, published, partially/fully replicated, degraded/error. ACK only after verified local durable persistence; devices beyond 30-day horizon excluded from full-replication criterion. **Why:** Meaningful UI. **Consequence:** Published is not permanent; report replica set and observation age.

### ADR-025 — Configurable network privacy
**Decision:** Private default, use Veilid private routes where supported; Performance explicitly permits less-private transport. Never silently fall back. Always E2EE; minimize metadata, separate app and network identities. **Why:** Privacy with explicit trade-off. **Consequence:** Private mode may block unsupported operations; no unconditional anonymity claim.

### ADR-026 — Optional ephemeral presence
**Decision:** Default off, authorized and E2EE, expiring online/activity/cursor information; no persistent history or correctness dependency. **Why:** Optional collaborative UX. **Consequence:** Presence is best effort and may be stale.

### ADR-027 — Transferable single administrative authority
**Decision (v0.2 revision):** Supersedes deterministic surviving Owner. One Owner user and one designated administrative device per Space. Planned device transfer is authenticated by current admin; ownership transfer explicitly authorizes a successor Owner and their designated device. Emergency takeover uses the current Owner’s root recovery phrase/keys, a fresh device and a new signed administrative generation. The old device loses admin authority when replacement is learned; root recovery must not resurrect legitimately transferred ownership. **Why:** Simplify routine authorization while supporting device loss. **Consequence:** Exceptional recovery/transfer/equivocation conflicts and discovery/freshness remain G2/G3/G4 gates. Fail closed on unresolved administrative conflicts; local editing remains available. No consensus or mandatory external service.

### ADR-028 — Root key management
**Decision:** Recovery-derived root identity from 256-bit seed represented by 24 words; domain-separated root keys. Root secret not permanently stored on everyday devices; first device root-signed, later devices delegate. Root public keys known; optional encrypted backup of seed, not Private User Space. **Why:** Recover identity without daily root exposure. **Consequence:** Lost phrase and all devices means identity lost unless backed up; exact mnemonic/derivation and delegation pending.

### ADR-029 — Configurable device revocation scope
**Decision:** DeviceOnly default retains previously valid descendants; Cascade also revokes devices whose authority depends exclusively on revoked device. Concurrent revoke defeats delegation. Rotate affected Space and Private User Space keys; preserve causal security history; root override. Revoking the designated administrative device does not automatically appoint another; perform explicit transfer or root-authorized recovery. **Why:** Flexibility without default mass lockout. **Consequence:** Requires explicit authorization proof graph and deterministic policy.

### ADR-030 — Root recovery resets device authorizations
**Decision:** Root recovery introduces new authorization epoch, invalidates all prior device authorizations, creates fresh credentials, rotates affected keys and re-links legitimate devices. User ID/membership/permissions remain if valid. **Why:** Lost devices may be compromised. **Consequence:** Shared Space rotation requires its designated administrator; if the lost device was admin, recover administrative authority explicitly under ADR-027. Reset is eventually learned.

### ADR-031 — Automatic encrypted recovery records
**Decision:** Automatic Veilid recovery records encrypted to root public encryption keys plus optional portable backups. Approved devices update without root private keys. Restore available discovery, memberships and keys but never revoked permissions. **Why:** Recovery without manual backups alone. **Consequence:** Stable, dynamic, revocable discovery and freshness are critical unresolved gates; DHT is best effort.

## Wire format and operations

### ADR-032 — Versioned backward compatibility
**Decision:** Separate library, protocol, suite, Loro and backup versions; compatible minor updates, breaking major upgrades via authenticated administrative revision, unknown optional fields safely preserved/ignored, unknown critical features fail closed. No silent downgrade. Incompatible devices retain local state and resume after compatible upgrade/horizon rules. **Why:** Sustainable evolution. **Consequence:** Need explicit upgrade conflict and transition rules.

### ADR-033 — Deterministic CBOR
**Decision:** Numeric field IDs, deterministic CBOR, native Loro bytes, raw binary attachments, optional JSON diagnostics, CDDL schema and public binary vectors. **Why:** Efficient standardized signing representation. **Consequence:** Specify exact deterministic profile, validation and signed bytes.

### ADR-034 — Capacity-maximizing fixed chunks
**Decision:** Fixed plaintext chunks sized from Veilid subkey maximum minus exact format overhead; final chunk may be shorter. Pack records, encrypted signed manifests, individual integrity, hierarchical manifests, resumable parallel transfer, same ciphertext over direct/DHT; dedup within Space/epoch. **Why:** Minimize subkey operations. **Consequence:** Final chunk constant and layout depend on wire/record constraints.

### ADR-035 — Adaptive lossless compression
**Decision:** Compress before chunk/encrypt if useful; Zstandard preferred subject to native/WASM compatibility. Never lossy-transform attachments; versioned compression, bounded decoding. Separate confidentiality domains. **Why:** Reduce bandwidth/storage. **Consequence:** Exact policy and compression side-channel review pending.

### ADR-036 — Resource-aware repair of live synchronization data
**Decision (v0.2 revision):** Periodically verify and repair required live encrypted objects, security/discovery evidence and unreplicated updates using eligible full replicas. Read devices may republish existing authenticated bytes, never author new content or membership. Randomize scheduling, prioritize critical metadata and observe budgets. Stop maintaining obsolete/checkpointed objects; no permanent backup expectation. **Consequence:** Data may disappear if replicas and temporary DHT copies are lost.

### ADR-037 — Platform-aware contribution
**Decision:** Encourage participation in public Veilid network (unrelated peer data/routing/relaying where supported), automatic adaptation to charging/network/battery and configurable budgets; reuse Veilid controls. **Why:** Sustain shared public infrastructure. **Consequence:** Browser and OS capability constraints; verify actual API, do not claim unsupported behavior.

### ADR-038 — Single active identity initially
**Decision:** One active engine/user per installation, namespaced local storage, avoid unnecessary global singletons; defer simultaneous multi-identity support unless nearly free. **Why:** Limited use case benefit. **Consequence:** No public multi-account guarantee; future expansion should not change protocol.

### ADR-039 — Local diagnostics
**Decision:** Structured local logging and metrics, configurable verbosity, bounded diagnostics and redacted export; Rust tracing preferred. No external telemetry or automatic crash reports. **Why:** Privacy and independence. **Consequence:** Host app chooses any external reporting independently; never log secrets/content.

### ADR-040 — Lightweight internal interfaces
**Decision:** Isolate Veilid, Loro, storage and cryptography behind focused internal interfaces with test doubles; no public provider/plugin architecture. **Why:** Testability and maintenance. **Consequence:** Replacing dependencies still likely requires substantial work and protocol evolution.

### ADR-041 — Document-level atomicity
**Decision:** Atomic local commits within one document; no cross-document atomicity or distributed transaction coordinator. Stable references; business invariants across docs are app-owned. **Why:** Simpler independent replication. **Consequence:** Remote devices may see parts of multi-document workflow at different times.

### ADR-042 — Local metadata queries
**Decision:** ID lookup, lists, metadata filtering/sorting/pagination, local derived rebuildable indexes. Content-specific search/indexes app-owned. **Why:** Useful generic API without query engine. **Consequence:** No extra replicated index state.

### ADR-043 — Reactive subscriptions
**Decision:** Engine, User, Space, Document, Attachment notifications including initial state, local/remote origin and post-persistence change; coalescing, granular where Loro supports, cancellable; no durable event stream. **Why:** Responsive UI. **Consequence:** On missed events, reload authoritative local state.

### ADR-044 — Standard references
**Decision:** SpaceRef, DocumentRef, AttachmentRef, UserRef, DeviceRef, library resolution and explicit deleted/inaccessible status. Cross-Space allowed, no implied access. No automatic traversal, reverse index or referential integrity. **Why:** Convenience without graph engine. **Consequence:** Relationships and cascades app-owned.

### ADR-045 — Explicit attachment lifecycle
**Decision:** Immutable attachments in Space, reusable across documents; explicit app deletion and replicated tombstone; underlying GC only when no retained object depends on chunks. **Why:** Avoid interpreting app-specific CRDT contents. **Consequence:** App manages unused attachment lifecycle.

### ADR-046 — Durable commits
**Decision:** Commit reported only after document changes and outbox atomically persisted locally; security changes durable before acknowledgment, recover queues and partial transfers after restart. No weaker configurable mode. **Why:** Mobile termination resilience. **Consequence:** Underlying TableStore/browser durability limits must be tested and documented.

### ADR-047 — Automatic retries
**Decision:** Structured errors, persistent retry with exponential backoff and jitter, wake on improved conditions, manual retry, isolation to affected object/Space. Preserve unpublished changes without arbitrary expiry. **Why:** Reduce app burden. **Consequence:** Permanent/security failures must not retry blindly or bypass validation.

### ADR-048 — Open application profiles
**Decision:** Independent apps may implement same globally unique developer-defined profile; no registry, explicit installation/device authorization, no implicit sharing of local credentials or storage. **Why:** Interoperability and no vendor lock-in. **Consequence:** Same identifier is not proof of semantic compatibility.

### ADR-049 — Comprehensive automated testing
**Decision:** Unit/integration, property, network simulation, security/fuzz, crash, performance, native/WASM and public conformance suite. Independent security audit recommended before production. Formal verification deferred except targeted use. **Why:** Distributed security and reliability risks. **Consequence:** Tests do not establish proof; production gates required.

### ADR-050 — Permissive licensing
**Decision:** MIT OR Apache-2.0 for software, bindings, reference apps, schemas and test vectors; CC BY 4.0 for specs and developer docs. **Why:** Commercial and open adoption. **Consequence:** Dependency licensing must be checked before release.

### ADR-051 — Incremental implementation; Flutter-first feature delivery
**Decision (v0.2 revision):** Retain ten implementation phases and Rust native/WASM compatibility from day one. Flutter/Dart native and web is the first feature-complete SDK; Rust, Swift, Kotlin and TypeScript compatibility and smoke tests remain from foundation, with complete non-Flutter wrappers following as capacity permits. Mandatory causal pruning is implemented with replication, not deferred to resilience phase. Specs, ADRs and tests evolve with code; no separate feasibility project. **Consequence:** Release claims follow tested target coverage; exact dependency/bridge selection remains open.

