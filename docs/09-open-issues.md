# VeiSpace — Open design gates and risk register

These are not new architectural choices already approved. They identify work needed to make the agreed architecture implementable and testable. No standalone feasibility project is required; close gates within the vertical slices that depend on them. Never enable a production path by assuming an unresolved property.

## Blocking design gates

| Gate | Decision to close | Required deliverable / exit condition | Blocks |
|---|---|---|---|
| G0 | Pin dependencies and platform toolchains; license compatibility; Veilid startup/transport/table API | Reproducible native + browser build, native/Web Flutter smoke calls, dependency/license inventory, actual API capabilities and explicit platform exceptions | Foundation release, distribution |
| G1 | Veilid-native classical suite/API, key-envelope composition/transcripts, IDs, canonical encoding, mnemonic/root derivation, nonce strategy, future PQ migration | Written reviewed construction, exact registered fields and suites, known-answer positive/negative vectors, native/WASM parity, entropy and memory bounds | Protected objects, identity, network publication |
| G2 | Sequential Space and identity authority, admin transfer/recovery, exceptional forks, epoch issuance and content provenance | Reviewed transition machine, authority continuity and fork/recovery proofs, revocation/rekey liveness, authenticated Loro actor/snapshot policy, permutation tests | Shared publication, membership, device revocation/root reset |
| G3 | Stable discovery and replica locator bootstrap, writer churn, revocable repair, archive/device bootstrap and native DHT semantics | Concrete Veilid record layouts, writer keys, locator derivation/traversal, signed head/checkpoint rules, dynamic member/device discovery, asynchronous retrieval and archive-supplied restore tests with retired/unavailable writers, explicit freshness limit | Asynchronous replication, dynamic membership, recovery |
| G4 | Invitation/linking, key provisioning and recovery/backup formats | Targeted preauthorization, generic approvals, binding and expiry/replay rules, all-device-loss/root reset and stale-backup tests, distinction between data-only restore and identity recovery | Shared invitations, device link and recovery |
| G5 | Durable transaction scope, checkpoint/GC and limits | Atomic TableStore persistence verified or journal design, crash test matrix; Loro shallow snapshot dependency and tombstone rules; time/skew/ACK criteria; exact size accounting and concurrent quota policy | Durable commit claims, compaction, full-replication status |
| G6 | Wire and compatibility freeze | Registered CBOR schema, signed field policy, version negotiation/upgrades, record/chunk limits, format migrations, public positive/negative conformance vectors | Protocol v1 designation |
| G7 | Production readiness | Independent security review and remediation, platform/support matrix, tested packaging, measured resource usage, disclosure and vulnerability response, third-party notices | Production release |

## Specific questions to answer during implementation

### G1: cryptographic construction and data format
- Which pinned Veilid cryptographic API supports the reviewed classical key envelope, signatures, AEAD, hashing and key derivation on native/WASM? What exact transcript binds identities, suite, context, keys and ciphertext? If missing, stop and review a small established dependency; no custom primitive or assumed PQ capability.
- What byte-level deterministic CBOR profile and signed/AAD fields are used? How are optional fields preserved? How are IDs and nonce uniqueness ensured across retries and restores?
- Which seed-to-root derivation, 24-word encoding and root-suite upgrade preserve identity? Is a root secret rotation possible without changing user ID? Define recovery from compromise separately from loss.
- Choose precise chunk overhead, bounded flat manifest size, compression policy and archive entry/restore bounds. Whole-object reuse only; no deterministic encryption for deduplication.

### G2: security reconciliation
- Determine validity of operations authored in a causal past later defeated by concurrent removal, including transitive grants and snapshots derived from invalid content. Define pending/accepted/quarantined states and rebuild rules.
- Specify single-admin generation and predecessor validation, successor acceptance, former Owner role, transfer/recovery races, clone/equivocation, stale restores and explicit fork quarantine/recovery. Root takeover must not restore transferred ownership.
- Shared epoch issuance belongs to designated admin. Define authenticated rekey requests from ordinary members and safe pending behavior when admin is unavailable; known compromised epochs cannot carry new publications.
- Resolve concurrent root resets, stale identity registry generations, key epoch forks and upgrade operations. Decide how an authenticated checkpoint summarizes security history without allowing revocation rollback.

### G3/G4: discovery and recovery
- Veilid record schemas are immutable. How do known invitation, device and archive locators reach current independent writer records through churn and transfers? No automatic phrase-derived recovery directory. Verify native DHT transactions, deferred writes, flush, cancellation, watches and rehydration before relying on them; do not infer global finality.
- How do new replica advertisements become discoverable without a fragile single head? What is the repair process for lost directory segments and an unavailable original writer? Bound directory traversal and abuse; signatures prevent forgery, not suppression.
- How does a targeted invitation provide asynchronously usable admission and appropriate keys while still rotating on join and honoring cancellation? How does generic invite request reach the designated administrator? How is joining device proof bound to actual user?
- Which archive entries and authority proofs are mandatory? How is a stale archive detected if no high-water mark exists? What happens when necessary ciphertext or key material is no longer available? Present uncertainty rather than invent a globally fresh read.

### G5/G6: storage and evolution
- Is TableStore transaction atomic scope and successful commit durability sufficient on all target platforms? What are browser eviction implications? Use crash injection to substantiate guarantees.
- Define 30-day observation, trusted clock assumptions, unknown devices, ACK eligibility and retention floor without using wall-clock time for authority. Mandatory local history reclamation and retirement of obsolete DHT content must be proven in P4; specify bounded behavior when safe pruning is blocked. Verify Loro import behavior at shallow checkpoints; retain local recovery copies before replacement.
- Exact attachment/document/live Space byte accounting and concurrent limit conflict handling; local soft quotas cannot produce silent divergence. Decide manifest/chunk field sizes and physical DHT packing.
- Specify major version transitions and competing upgrade decisions, suite retirement, old device rejoin, optional fields and data migration. Ensure downgrade resistance.

## Risk register

Severity and likelihood are qualitative engineering assessments, not measured probabilities. H/M/L = high/medium/low. No risk is considered closed merely because an ADR exists.

| ID | Risk | Severity / likelihood | Treatment / owner role |
|---|---|---|---|
| RISK-01 | Public DHT eviction and all replicas offline make data unavailable | H/H | Best-effort repair, explicit degraded state, full local replicas, backups; replication lead |
| RISK-02 | Stable dynamic discovery cannot meet no-shared-writer and root-offline requirements | H/M | G3 early in replication design; demonstrate churn and archive-supplied recovery, escalate if incompatible; protocol lead |
| RISK-03 | Incorrect concurrent auth reducer leaks future keys or accepts unauthorized edits | H/M | G2 deterministic spec, adversarial/property tests, targeted formal analysis where justified; security lead |
| RISK-04 | Admin loss, equivocation or recovery/transfer race leaves ambiguous authority | H/M | Explicit root takeover, continuity/fork validation, no automatic survivor, quarantine, transfer and loss tests; security lead |
| RISK-05 | Veilid native crypto APIs lack needed secure composition or platform support; eventual PQ migration | H/M | G0/G1 validate pinned native API and reviewed suite, benchmark and audit; no initial PQ claim; crypto lead |
| RISK-06 | Root phrase compromise allows malicious reset | H/M | User education, root offline and excluded from archive; define incident migration; security lead |
| RISK-07 | Browser persistence/secure storage differs; quota eviction or page termination loses local copy | H/M | Durable transaction tests, explicit browser warning, backups, no false durability claim; platform lead |
| RISK-08 | Full replication and repair stress mobile battery or public network | M/H | Budgets, prioritization, measurements, tune provisional limits, avoid duplicate work; replication lead |
| RISK-09 | Shallow Loro snapshots invalidate old updates or resurrect deleted data | H/M | G5 dependency tests, retention and recovery copy, lifecycle tombstones; document lead |
| RISK-10 | Flutter Web bridge or native packaging incompatibilities | H/M | First-class day-one build smoke, Dart JS interop alternative same core, supported matrix; SDK lead |
| RISK-11 | Public network bootstrap/relay/private routes unsupported in some environments | H/M | Platform capability checks, do not weaken default privacy, report degraded, no mandatory app relay; platform lead |
| RISK-12 | Dependency license or upstream breaking changes limit distribution | M/M | Pin versions, SBOM, notices and legal review; release lead |
| RISK-13 | Fresh recovering device sees stale but valid records | H/M | Signed high-water marks when available, cross-check replicas, expose unknown freshness; security lead |
| RISK-14 | Malicious peers exhaust parsing, storage or retry resources | H/M | Bounded decoding, staging, backoff, caps, fuzz and stress tests; protocol lead |
| RISK-15 | Plaintext archive exposes content and exported Space keys if destination compromised | H/M | Explicit export warning, user-selected secure storage, no root or reusable device secret export; security lead |
| RISK-16 | Native transport deferred write delivered after known revocation, or queued success mistaken for publication | H/M | G0/G3 tests; gate or cancel sensitive queued writes; separate intent/publication/ACK; replication lead |

## Decisions deliberately deferred

The project name is settled: VeiSpace. Exact crate/package names, registry availability and naming/trademark compatibility, exact dependency versions, platform minimum OS/browser versions, specific compression threshold and benchmark targets, CI provider, release cadence and reference application UX. These are engineering choices, not permissions to weaken the architecture. Assign named owners only when team composition is known.

## v0.3.1 gate evidence

| Gate | Additional exit evidence |
|---|---|
| G0 | Four platform/backend results under ADR-052 and a complete locked-build validation on dependency changes. A test credential store leaves the production-backend check open. |
| G2 | Identify the authority and provenance evidence retained after coalescing. Demonstrate rejection before sending any newly unauthorized content in C62. |
| G5 | Demonstrate atomic recovery, writer exclusion and handover, preservation of both unsent edits in C62, and distinct size and failure measurements in C59–C63. |

Before implementing publication, settle the retention and reauthorization design against C62. The milestone 1 change token identifies pending work locally. Its sufficiency as publication evidence remains open.

C59 and C63 now have executable regression cases for the notes profile.
G5 still requires qualification of physical power loss and real backend
capacity and eviction behavior. Track removal of the local IndexedDB patch
against upstream release evidence and the two browser rejection scenarios.

C62 local recovery now retains distinct saved Loro frontiers atomically.
The remaining gate work is to bind edits to reviewed authority evidence,
surface the authorization block reason and demonstrate zero submissions
after authenticated revocation. Keep pending history until that policy can
safely retire it.

The Rust local-only publication status supplies a fail-closed SDK result for
existing notes. C62 still needs the G1 authorization transcript and the G2
verified authority reducer before a shared preflight can accept revocation
evidence. The proposed preflight and its sender assertions are recorded in
the security specification.

The identity revocation transcript candidate has native exact-byte and
Veilid signature-binding fixtures. G1 review and wire registration remain
open. G2 still needs validated issuer-to-key binding, replay and fork
handling, and integration into the C62 sender test.

The approved revocation policy is exercised in the controlled C62 harness on
Linux and Chromium. It accepts signed successors only from the trusted fixture
administrator, persists up to 32 revisions, returns a structured missing-
predecessor result without admitting that revision, treats replay as
idempotent, and reports a fork for conflicting successors. It rejects
descendants after a known fork and preserves fork evidence across restart.
Shared authority bootstrap, production encoding and validation, full recovery
from authority forks, and production dispatch remain outside that controlled
scope. This fixture does not close G1 or G2.
