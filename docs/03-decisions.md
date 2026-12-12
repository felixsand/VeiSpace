# VeiSpace — Architecture decision register

Baseline v0.3.1 | 52 numbered decisions | 2026-12-06

Project naming: VeiSpace (approved 2026-12-06). The approved project name is unchanged in v0.3; architectural revisions are tracked in docs/11-revision-review.md.

Each entry preserves the accepted policy, motivation and main consequence. Concrete algorithm choices not yet finalized remain proposals. Later decisions refine earlier ones. ADR-038 is recorded as the accepted working direction after the user's conditional preference for simplicity, rather than a separate explicit yes to the final wording.

## Identity, collaboration and persistence

### ADR-001 — Offline horizon and preservation
**Decision:** Devices offline for more than 30 days rebuild from available snapshots and updates, without automatic loss of membership. Preserve unpublished edits as a local recovery copy by default; Discard requires explicit choice. **Why:** Bound retained history without silent data loss. **Consequence:** The horizon is a library policy, not a guarantee of DHT retention; rebase/recovery UI may be required.

### ADR-002 — Roles and single Space administrator
**Decision (v0.2 revision):** Exactly one Owner user per active Space, with exactly one designated administrative device. Owner devices inherit ReadWrite content capabilities, but only the designated device may issue membership, role, Space deletion, upgrade or shared epoch revisions. ReadWrite creates/edits/deletes content; Read reads and repairs. No field ACLs. The Owner cannot leave or downgrade without an effective ownership transfer. **Why:** Reduce ordinary authority conflicts without constraining collaboration. **Consequence:** Administrative availability depends on the designated device or recovery; see ADR-027.

### ADR-003 — Online administration, offline content
**Decision (v0.2 revision):** The designated administrative device requires Veilid connectivity and retrieval of available security state to administer a shared Space. No other member must be online for routine administration. Content remains offline-first on all authorized devices. **Why:** Reduce stale administration. **Consequence:** Connectivity is not proof of global freshness; if admin unavailable, routine membership changes wait or authority is recovered/transferred.

### ADR-004 — Single identity administration device
**Decision (v0.3 revision):** Each user has exactly one designated identity administration device; only it authorizes or revokes the user’s other devices through a signed sequential device registry after retrieving available security state while connected. All approved devices inherit valid content permissions but neither Space nor identity administration automatically. Planned transfer requires current admin authorization and successor proof; emergency takeover uses root authority with fresh credentials. Explicit cross-app linking only. **Why:** Remove delegation graphs and ordinary device-admin races. **Consequence:** Other devices can request pairing but cannot approve it; identity admin availability or recovery is needed for registry changes. Space admin is a separate designation.

### ADR-005 — Device linking, root identity recovery and portable archive
**Decision (v0.3 revision):** Link through the designated identity administrator. Recovery phrase reconstructs root identity and permits validated reset; membership discovery, keys and content are recovered from an available device or a user-maintained portable archive. Backup export is intentionally unencrypted by VeiSpace; protection is the user/application storage responsibility. No reusable private device or root seed export in the standard archive. **Consequence:** Phrase alone does not rediscover Spaces or restore data; without archive or surviving authorized replica, recovery may be identity-only.

### ADR-006 — One profile, many documents per Space
**Decision:** Immutable application profile identifier per Space; multiple independent Loro documents and binary attachments, app-defined schemas. Space-wide permissions. **Why:** Reusable library without imposing app models. **Consequence:** No per-document or field permissions.

### ADR-007 — Full replication only
**Decision (v0.2 revision):** Every eligible device stores all live documents and attachments. No selective or on-demand-only replication mode. All eligible devices may repair authenticated existing objects. **Why:** Predictable complete offline access. **Consequence:** Bound attachment and total Space size; expose incomplete replicas and resource limitations.

### ADR-008 — Resource limits
**Decision (v0.2 revision):** Application-configurable limits within protocol ceilings: attachment original bytes maximum 5 MiB (5,242,880 bytes; apps may choose lower); other provisional default/ceiling pairs remain Loro document 2/10 MiB, live Space content 50/250 MiB, members 20/100, devices 50/250. No silent discard. **Why:** Limit network and mobile cost while keeping full replication. **Consequence:** Other ceilings are unvalidated; define size accounting and concurrent growth behavior before protocol freeze.

### ADR-009 — Veilid-native cryptography; PQ migration later
**Decision (v0.3 revision):** Use Veilid cryptographic services for application-layer signatures, public-key key establishment/envelopes, authenticated encryption, random generation and hashing where suitable. Pin a reviewed supported classical suite and exact authenticated transcript; separate VeiSpace identity/keys from transport credentials. No independent PQ implementation initially. When Veilid offers supported PQ cryptography, evaluate and explicitly migrate via versioned authenticated upgrades, including identity continuity and key rotation. No silent downgrade. **Consequence:** Initial releases are not quantum resistant; recorded classical ciphertext may remain vulnerable to future quantum attacks. Transport protection alone is insufficient; G1 validates actual API suitability and secure composition.

### ADR-010 — Space epoch encryption
**Decision (v0.2 revision):** Hierarchical Space epoch keys; per-object/document/metadata derivations, separate Private User Space keys. Designated administrator issues shared epoch revisions and per-recipient key envelopes; rotate on new user admission, user removal, device revocation/root reset, compromise or manual rotation. No routine rotation for adding a trusted device or downgrade retaining read access. Existing historical ciphertext need not be rewritten. Retain keys necessary for live content and required history; new members receive keys needed for live content, with potential historical disclosure acknowledged. **Consequence:** When administrator unavailable after known revocation, block new publication under affected compromised epoch and show rekey pending; local editing continues. Exact key envelope/provisioning protocol remains G1/G2/G4.

### ADR-011 — Sequential Space security authority
**Decision (v0.2 revision):** Space membership and shared key changes are a signed chain of revisions issued by the designated device within an administrative generation. Each references its predecessor and scope, and must be validated against effective authority. No equal-Owner merge, automatic survivor, timestamp last-write-wins or rollback-both rule. Identity device registry is separately sequential; application content remains causal and independent. **Why:** Eliminate ordinary multiwriter membership conflicts. **Consequence:** Compromised/cloned admin, transfer or root recovery can still fork; quarantine unresolved authority and dependent publication/key release, preserve local edits, and define recovery and branch precedence at G2. Revocation cannot retract disclosures already made.

### ADR-012 — Reauthorize offline outbox
**Decision:** Revalidate pending changes against known membership/device state, re-encrypt with current epoch before publication; preserve changes locally when Read-only/removed, reject revoked-device publications, hold when uncertain. Apply 30-day rebuild rule. **Why:** Prevent stale permission use. **Consequence:** No instantaneous knowledge across partitions.

### ADR-013 — Veilid DHT storage and native services
**Decision (v0.3 revision):** Use authenticated discovery, independent single-writer device streams and immutable encrypted objects. Prefer DFLT and Veilid-native watch, deferred-write, flush, inspection, rehydration and transaction APIs where supported and appropriate. Verify their guarantees on pinned native/WASM versions; never confuse transport sequence or transaction success with global authority finality. Maintain minimal durable application outbox, dependency/ACK state and repair only where native mechanisms cannot provide required behavior. Authorized replicas can republish exact authenticated ciphertext under independent writer credentials. **Consequence:** Dynamic writer discovery, repair addressing and stale queued writes remain design gates.

### ADR-014 — Mandatory causal checkpointing and history pruning
**Decision (v0.2 revision):** Implement pruning in initial replication, not as optional optimization. Maintain recent history for the 30-day operational horizon, validated recoverable checkpoints and required acknowledgments; stale devices beyond horizon no longer block safe GC and may rebuild with unpublished edits preserved. Physically reclaim obsolete local application history, snapshots and unreachable chunks through supported storage operations; stop maintaining obsolete DHT records and allow network eviction. Preserve compact authenticated lifecycle/authority evidence, active data and pending work. **Consequence:** Causal dependencies, not elapsed time alone, establish safety. No remote or forensic erasure guarantee; G5 defines bounded retention, explicit degradation and recovery when safe checkpoint cannot yet be produced.

### ADR-015 — Veilid-only, DHT-first synchronization
**Decision (v0.3 revision):** DHT is the initial and mandatory asynchronous data exchange mechanism; no secondary data plane, separate storage service or mandatory external backend. Direct Veilid content transfers are deferred optimization; notifications may use native watches and, if useful, Veilid messages. Portable unencrypted archives may be saved outside Veilid at user discretion. **Consequence:** DHT is not permanent backup; availability depends on live replicas and available records. No overlapping online sessions required when published data remain available.

### ADR-016 — Automatic sync with thin lifecycle controls
**Decision (v0.3 revision):** Automatic start/resume and application-level orchestration; use Veilid transport scheduling and deferred writes rather than duplicate network queues. Persist intent and reauthorize before submission; distinguish queued from published. Pause/resume/manual sync, bounded application work and foreground priority; best-effort background. **Consequence:** Suspended applications cannot guarantee progress.

### ADR-017 — Platform-level local protection
**Decision (v0.3 revision):** Veilid TableStore and ProtectedStore where supported; no additional on-device encryption scheme. E2EE for network data remains mandatory. Portable backups are unencrypted by VeiSpace and require user-selected external protection. **Consequence:** Host/browser compromise and exposed archives are outside the confidentiality guarantee; never silently wipe on storage/key errors.

### ADR-018 — App-controlled deletion
**Decision:** Authenticated replicated deletion, delete wins concurrent document edit; tombstones prevent resurrection; Designated administrative device deletes Space. Leave is distinct from shared deletion. Soft delete/recycle/undo belong to app. **Why:** Predictable shared deletion. **Consequence:** No remote physical erasure promise; garbage collect only safely.

### ADR-019 — Private User Space without automatic recovery directory
**Decision (v0.3 revision):** Encrypted Private User Space continues to synchronize profile, contacts, membership/discovery refs and necessary keys among approved user devices. Separate signed sequential identity registry governs authorization; catalog state is not authority. Rekey on revocation. No root seed and no phrase-derived network recovery directory. Archive exports relevant private state and refs. **Consequence:** Device linking and archive restore supply bootstrap; dynamic discovery for active synchronization remains required.

### ADR-020 — Contacts and invitations
**Decision:** Reusable cryptographic contact cards and Space invitation links/QR. Targeted authenticated invitation to known identity accepts without extra manual approval; generic link requires designated administrative device approval. Optional expiry/revocation, no direct Space key in link, no central directory. Contacts stored privately. **Why:** Simple yet controlled onboarding. **Consequence:** Asynchronous acceptance requires authenticated mailbox/discovery and anti-replay rules.

### ADR-021 — Hybrid document API
**Decision:** Common high-level cross-platform API; controlled native Loro functionality for Rust. All edits pass library permission, transaction, persistence and replication boundaries; reactive changes; Veilid internal. **Why:** Usability and advanced CRDT access. **Consequence:** No unguarded mutable raw Loro handle.

### ADR-022 — Application schema ownership
**Decision:** Library stores and syncs app-defined profile metadata/schema versions, preserves unknown data and may replicate unknown profiles. Applications decide compatibility, reader/writer requirements and migration. Library enforces only core protocol, crypto, replication and Loro format. **Why:** General-purpose library. **Consequence:** No library-imposed minimum app schema versions.

### ADR-023 — Hybrid metadata
**Decision:** Library-defined identifiers, display names for Space/document, profile ID, creation/lifecycle and format metadata. Mutable nonunique display names; app metadata (tags, description, type, color, schema, etc.) encrypted and Loro-merged; security records separately authenticated. **Why:** Common discovery plus extensibility. **Consequence:** Names not identifiers; security state not writable via metadata.

### ADR-024 — Simplified sync status
**Decision (v0.3 revision):** Expose local, pending, synchronized and degraded states (plus actionable errors); precise publication and per-device persisted ACK/coverage details on demand. Synchronized means all currently required known eligible replicas have acknowledged complete verified live content; do not claim globally complete discovery or permanent availability. Exclude known devices beyond offline horizon according to G5. **Consequence:** Publication queued in Veilid is not publication confirmed or replication.

### ADR-025 — Veilid default network privacy
**Decision (v0.3 revision):** Use Veilid’s default privacy and safety routing; no separate Performance mode or custom routing policy initially. Do not explicitly weaken defaults or silently fall back to less-private transport. E2EE always, separate application and transport credentials, minimal metadata. **Consequence:** Actual platform route availability and metadata exposure documented; no anonymity guarantee.

### ADR-026 — Presence deferred
**Decision (v0.3 revision):** No presence/cursor/online feature in initial release. A later optional encrypted ephemeral feature may be added without affecting correctness. **Why:** Remove auxiliary protocol and lifecycle complexity.

### ADR-027 — Transferable single administrative authority
**Decision (v0.2 revision):** Supersedes deterministic surviving Owner. One Owner user and one designated administrative device per Space. Planned device transfer is authenticated by current admin; ownership transfer explicitly authorizes a successor Owner and their designated device. Emergency takeover uses the current Owner’s root recovery phrase/keys, a fresh device and a new signed administrative generation. The old device loses admin authority when replacement is learned; root recovery must not resurrect legitimately transferred ownership. **Why:** Simplify routine authorization while supporting device loss. **Consequence:** Exceptional recovery/transfer/equivocation conflicts and discovery/freshness remain G2/G3/G4 gates. Fail closed on unresolved administrative conflicts; local editing remains available. No consensus or mandatory external service.

### ADR-028 — Root key management
**Decision (v0.3 revision):** Recovery-derived root identity from 256-bit seed represented by 24 words; exact mnemonic and derivation reviewed against Veilid crypto API (BIP39 candidate). Root private key not permanently retained on everyday devices or included in standard backup; root signs first identity administrator and emergency reset. Identity admin authorizes other devices sequentially. **Consequence:** Lost phrase and all devices means identity authority lost; an archive may still permit local data-only import. Root secret compromise/migration remains a gate.

### ADR-029 — One device revocation policy
**Decision (v0.3 revision):** Only current identity admin revokes specified device via signed sequential registry. No Cascade option or delegated descendant graph; previously independently approved devices remain authorized unless explicitly revoked or root reset. Rotate affected Private User Space and shared Space keys through appropriate administrators. Revoked administrative designation requires explicit transfer or root-authorized recovery; no automatic replacement. **Consequence:** Known compromised epochs block new publication until rekey, but local editing continues.

### ADR-030 — Root recovery resets device authorizations
**Decision:** Root recovery introduces new authorization epoch, invalidates all prior device authorizations, creates fresh credentials, rotates affected keys and re-links legitimate devices. User ID/membership/permissions remain if valid. **Why:** Lost devices may be compromised. **Consequence:** Shared Space rotation requires its designated administrator; if the lost device was admin, recover administrative authority explicitly under ADR-027. Reset is eventually learned.

### ADR-031 — Archive-based recovery; no automatic recovery records
**Decision (v0.3 revision):** Do not publish automatic root-encrypted recovery records or implement stable phrase-only discovery. Standard portable backup (proposed TAR via existing library) contains local state, membership/discovery refs, necessary epoch keys and pending edits, but no root seed or reusable device private credentials. Backup unencrypted; application must warn about sensitivity and delegate protection to chosen storage. Root phrase separately restores identity authority; archive or surviving authorized device supplies recovery data. Revalidate restored state before publication, never restore revoked permissions. **Consequence:** No guarantee of recovery without archive/surviving device; stale backup may contain historical plaintext or keys.

## Wire format and operations

### ADR-032 — Versioned backward compatibility
**Decision:** Separate library, protocol, suite, Loro and backup versions; compatible minor updates, breaking major upgrades via authenticated administrative revision, unknown optional fields safely preserved/ignored, unknown critical features fail closed. No silent downgrade. Incompatible devices retain local state and resume after compatible upgrade/horizon rules. **Why:** Sustainable evolution. **Consequence:** Need explicit upgrade conflict and transition rules.

### ADR-033 — Deterministic CBOR
**Decision:** Numeric field IDs, deterministic CBOR, native Loro bytes, raw binary attachments, optional JSON diagnostics, CDDL schema and public binary vectors. **Why:** Efficient standardized signing representation. **Consequence:** Specify exact deterministic profile, validation and signed bytes.

### ADR-034 — Capacity-maximizing fixed chunks
**Decision (v0.3 revision):** Retain fixed chunks derived from Veilid subkey maximum minus exact overhead, packed records, authenticated encrypted manifests and per-chunk integrity, bounded resumable transfer. Prefer flat bounded manifests with opaque immutable object IDs; remove cross-object chunk deduplication from initial implementation, retain simple whole-object reuse where practical. Hierarchical manifests only if required by validated size limits. **Consequence:** Final chunk constant, manifest bounds and record layout remain G1/G5/G6 details.

### ADR-035 — Adaptive lossless compression
**Decision (v0.3 revision):** Use established Zstandard-compatible implementation where native/WASM supported. Attempt bounded compression above a minimum size; keep only when useful, avoid custom file-type classification, never lossy-transform. Versioned format, strict decompression bounds and separate confidentiality domains. **Consequence:** Threshold and exact library remain profiling/integration details.

### ADR-036 — Veilid-native maintenance plus minimal application repair
**Decision (v0.3 revision):** Prefer Veilid watch, inspect, rehydration and native maintenance. Application repair only for required live objects, missing dependencies/alternate replicas and publication intent not covered by native APIs; eligible Read replicas may republish existing authenticated bytes, never author new content. Stop maintaining obsolete/checkpointed objects and use supported native retirement APIs; bounded budgets and no permanence promise.

### ADR-037 — Veilid-native network participation
**Decision (v0.3 revision):** Use Veilid defaults and lifecycle/configuration controls for public-network participation; no independent resource scheduler or detailed participation modes. Keep application-level bounds on own sync work and respect lifecycle/network constraints when available. **Consequence:** Validate actual API and platform support; no claims of arbitrary resource tuning.

### ADR-038 — Single active identity initially
**Decision:** One active engine/user per installation, namespaced local storage, avoid unnecessary global singletons; defer simultaneous multi-identity support unless nearly free. **Why:** Limited use case benefit. **Consequence:** No public multi-account guarantee; future expansion should not change protocol.

### ADR-039 — Local diagnostics
**Decision:** Structured local logging and metrics, configurable verbosity, bounded diagnostics and redacted export; Rust tracing preferred. No external telemetry or automatic crash reports. **Why:** Privacy and independence. **Consequence:** Host app chooses any external reporting independently; never log secrets/content.

### ADR-040 — Lightweight internal interfaces
**Decision:** Isolate Veilid, Loro, storage and cryptography behind focused internal interfaces with test doubles; no public provider/plugin architecture. **Why:** Testability and maintenance. **Consequence:** Replacing dependencies still likely requires substantial work and protocol evolution.

### ADR-041 — Document-level atomicity
**Decision:** Atomic local commits within one document; no cross-document atomicity or distributed transaction coordinator. Stable references; business invariants across docs are app-owned. **Why:** Simpler independent replication. **Consequence:** Remote devices may see parts of multi-document workflow at different times.

### ADR-042 — Basic local metadata queries
**Decision (v0.3 revision):** ID lookup, list and basic metadata filters; applications own advanced sorting, pagination, content search and indexes. Prefer simple catalog-derived lookup; no synchronized query index. **Why:** Avoid a generic query engine.

### ADR-043 — Reactive subscriptions
**Decision:** Engine, User, Space, Document, Attachment notifications including initial state, local/remote origin and post-persistence change; coalescing, granular where Loro supports, cancellable; no durable event stream. **Why:** Responsive UI. **Consequence:** On missed events, reload authoritative local state.

### ADR-044 — Minimal typed references
**Decision (v0.3 revision):** Provide SpaceRef, DocumentRef and AttachmentRef; stable user/device identifiers remain available for identity operations, no generalized UserRef/DeviceRef resolution API initially. Cross-Space references do not grant access; relationship semantics and cascades app-owned.

### ADR-045 — Explicit attachment lifecycle
**Decision:** Immutable attachments in Space, reusable across documents; explicit app deletion and replicated tombstone; underlying GC only when no retained object depends on chunks. **Why:** Avoid interpreting app-specific CRDT contents. **Consequence:** App manages unused attachment lifecycle.

### ADR-046 — Durable commits
**Decision:** Commit reported only after document changes and outbox atomically persisted locally; security changes durable before acknowledgment, recover queues and partial transfers after restart. No weaker configurable mode. **Why:** Mobile termination resilience. **Consequence:** Underlying TableStore/browser durability limits must be tested and documented.

### ADR-047 — Automatic recovery using native transport retries
**Decision (v0.3 revision):** Use Veilid deferred writes and retries for transport where suitable. Durable application outbox retains intent, security validation and dependency state; minimal bounded backoff for application tasks not covered by transport. Security-sensitive stale pending writes must not be blindly delivered after known revocation. Expose manual retry and structured errors. **Consequence:** Confirm queue cancellation/flush semantics or use suitable online-only writes; preserve unpublished work.

### ADR-048 — Open application profiles
**Decision:** Independent apps may implement same globally unique developer-defined profile; no registry, explicit installation/device authorization, no implicit sharing of local credentials or storage. **Why:** Interoperability and no vendor lock-in. **Consequence:** Same identifier is not proof of semantic compatibility.

### ADR-049 — Comprehensive automated testing using upstream test infrastructure
**Decision (v0.3 revision):** Retain unit, integration, property, security/fuzz, crash, performance, native/WASM and public conformance tests. Prefer Veilid mock API and virtual-network facilities if available and suitable; thin deterministic doubles only for uncovered behavior. Independent audit before production; targeted formal analysis as justified. **Consequence:** No assumed test API availability or unexecuted test claims.

### ADR-050 — Permissive licensing
**Decision:** MIT OR Apache-2.0 for software, bindings, reference apps, schemas and test vectors; CC BY 4.0 for specs and developer docs. **Why:** Commercial and open adoption. **Consequence:** Dependency licensing must be checked before release.

### ADR-051 — Incremental implementation; Flutter Rust Bridge first
**Decision (v0.3 revision):** Retain ten phases and native/browser WASM compatibility from day one. Flutter Rust Bridge preferred for generated Dart native/web bindings to same Rust API; validate pinned toolchain and bridge compatibility. Flutter first feature-complete SDK; Rust, Swift, Kotlin and TypeScript smoke builds and compatibility from foundation. Mandatory pruning in replication. **Consequence:** No parallel security implementation or untested parity claims; no separate feasibility project.

### ADR-052 — Local replica and platform qualification

Approved in v0.3.1. This decision refines ADR-008, 012, 038, 041, 046, 049 and 051 following the milestone 1 restart tests.

1. **Commit acknowledgement.** Commit a document revision and its pending publication intent in one local transaction before reporting success. On reopen, recover the matching pair. A rejected edit must preserve the previous committed pair. If termination interrupts the call before the caller learns the outcome, reopening may reveal either complete pair. Never expose a mixed pair.
2. **Writer ownership.** Allow one active writer per application storage namespace across SDK instances, processes and browser tabs. Acquire ownership before opening for mutation and hold it through the last outstanding commit. A competing opener may focus the existing editor, open read-only, or receive a structured busy result. After the owner exits, including abnormal exit, a new owner must be able to resume. Independently stored replicas retain normal CRDT collaboration semantics.
3. **Platform evidence.** Qualify each OS or browser, SDK and storage backend separately. Record build, bridge invocation, application restart with restored content, and use of the production credential backend as four independent results. Record toolchain and dependency versions, configuration, commands, observed outcomes and any fixture substitutions. Mark unexecuted or blocked checks explicitly.
4. **Pending publication.** A newer intent may replace an older one only if the retained state preserves all unsent work and enough provenance to reauthorize publication or recover blocked changes. Where this cannot be established, retain the earlier work. Before publication, validate the two-edit restart and revocation scenario C62. G2 governs authorization and provenance. G5 governs local retention and recovery.
5. **Size accounting.** Measure live logical content using a documented profile encoding (UTF-8 bytes for the notes text), serialized snapshot size using the actual export length, and retained history using a documented Loro history measurement with units, frontier and export mode. Snapshot bytes minus logical bytes is not a history measure. Record backend quota separately. On a budget failure, return a structured limit or storage error and preserve the readable prior state and pending work. Numeric limits from the example remain provisional pending measurements on representative devices.
6. **Dependency changes.** Review and build the complete locked dependency set. Record matched upstream components and toolchains in the implementation inventory, regenerate bindings and check the resulting diff, then run native and browser restart tests. Report exceptions per target before making a compatibility claim.

### ADR-053 — Security lifecycle policy clarification (approved 2026-12-12)

Refines ADR-027–031 and 052. Product owner approved: former Owner becomes
ReadWrite after valid ownership transfer; unresolved authority conflicts
quarantine publication while permitting local edits; recovery without archive
or surviving replica restores identity only; browser is supported with explicit
weaker credential storage guarantees; root compromise supports explicit root
migration with identity continuity where verifiable. Compromised-root signatures
alone cannot establish trustworthy continuity. No automatic fork winner, admin
promotion, or restoration of transferred ownership. Exact migration evidence
and conflict resolution remain G1/G2/G4 review items. Approval of these policies
is not approval of a cryptographic construction or closure of any gate.
