# VeiSpace — Coding agent instructions

## Objective

Implement VeiSpace, the decentralized collaboration library described in this package using incremental vertical slices (ADR-051). This is an approved architecture baseline, not a fully specified or audited production protocol. Do not invent missing security properties or claim tests passed without running them.

Use VeiSpace as the project name and `veispace` as the proposed repository/package stem. Do not treat illustrative SDK symbols, package identifiers or protocol labels as frozen names.

## Before editing

1. Read README.md, docs/01-requirements.md, docs/02-architecture.md and docs/03-decisions.md. The ADR register, including the approved v0.3.1 addition ADR-052, and docs/11-revision-review.md are product-policy authority; v0.3 supersedes conflicting older wording.
2. Read docs/07-implementation.md for the next work item and docs/09-open-issues.md for gates. Consult protocol/security/SDK/test specs for the affected component.
3. Start with Phase 1. No standalone feasibility phase, but test actual dependency APIs and supported targets within implementation. Record exact versions and evidence. Flutter native AND Flutter Web are the first feature-complete SDK. Keep Rust native/WASM and Swift/Kotlin/TypeScript compatibility and smoke builds.
4. Identify linked requirement/ADR and unresolved gate in every change. If a necessary detail is open, write a concrete design proposal and testable acceptance criteria. Do not silently change approved architecture or enable unsafe network functionality.

## Engineering rules

- One Rust core, local-first and mobile-first. Veilid networking/TableStore, native Loro CRDT, browser WASM from day one. No custom CRDT or replacement network, mandatory central services, implicit cross-app access, extra at-rest encryption, selective replication, per-field ACLs or cross-doc transactions.
- Space authority is a signed sequential chain separate from CRDT data: exactly one Owner and one designated admin device, explicit transfers and root-authorized emergency recovery. Identity administration uses its own single-device signed sequential registry; only designated identity admin links/revokes devices, no cascade/delegation graph, root reset and explicit transfer. Never automatically grant admin to another Owner device or choose an arbitrary fork winner. Network writer signatures do not establish user role. Use Veilid native crypto for application-layer signatures, encryption, key distribution and hashing where suitable. No independent PQ suite initially; future migration reviewed and versioned. No hand-rolled primitives; no production suite or signed wire bytes before G1 review. No silent downgrade, root seed storage on everyday devices, shared device writer keys or public writable discovery secrets.
- Durable local transaction + outbox before success, verified local persistence before ACK. Preserve blocked/unsent edits by default. No automatic data wipe. Mandatory causal pruning in initial replication; preserve live state, pending work and sufficient lifecycle/authority evidence. Stop maintaining obsolete DHT objects. Attachments have a hard 5 MiB original-size ceiling. Veilid only, no secondary data plane; backups are standard unencrypted TAR archives stored wherever users choose, with an explicit plaintext/key warning; no root seed or reusable device credentials; no automatic network recovery directory. Network absence is not evidence of deletion or revocation; no globally latest claim.
- Bounded decoding, allocation, transfers, retries, compression and logs. Treat all peer input as untrusted. No content/keys/phrase/invite tokens in diagnostics. No external telemetry. Use test-only deterministic secrets solely in fixtures.
- Keep internal abstractions small; use pinned dependencies, portable code and idiomatic bindings. No public provider plugins. Document platform-specific limitations and unsupported capabilities rather than fake success.
- Test native and WASM per phase; add bridge smoke and semantic tests as APIs grow. Prefer native Veilid mock/virtual-network facilities where available, thin missing test doubles and controlled live tests. Avoid flooding public DHT. Explicitly document any skipped tests and reason.
- Prefer Veilid DHT single-writer schemas, native watches, deferred writes, flush, inspection, transactions where appropriate and rehydration; validate pinned semantics. Never treat a queued write as publication, native transactions as authority finality, or a stale queued sensitive write as authorized. Keep minimal application outbox and uncovered repair. DHT-only initial content exchange; no direct-content protocol, presence, custom network scheduler, general query engine or extra backup encryption. Prefer native Loro frontiers, import/export, shallow snapshots and change subscriptions. Keep lifecycle and signed authority validation outside untrusted CRDT data.

## First task to execute

Scaffold repository per Phase 1 (proposed module boundaries may be consolidated). Add pinned Rust toolchain, workspace, formatting/lint/check scripts and native/browser CI. Add minimal actual Loro and Veilid TableStore/engine startup adapter tests. Add a shared Rust version/smoke call through UniFFI Swift/Kotlin, wasm-bindgen TypeScript and Flutter Rust Bridge-generated native/web bridge. Record pinned versions, license SPDX and build/support evidence, then implement the local collaboration slice. Do not publish production user data in this task.

## Reporting format for each completed change

- Work item / ADR / requirement / gate.
- Files and behavior implemented; explicit limitations or deviations.
- Commands executed and actual test results (including target/toolchain and skipped tests).
- Security/compatibility impact and remaining blockers.
- Next ordered work item.

Update specifications, test cases and versioned ADRs alongside code. Keep proposed details marked until reviewed. A gate closes only with its exit evidence; production requires G7. Protocol CDDL draft is illustrative, not a production schema. Do not label scenario backlog as an executed test suite.
