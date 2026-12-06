# VeiSpace — Implementation plan and delivery backlog

Status: proposed work breakdown implementing ADR-051. No calendar estimates or staffing commitments are assumed. Phases are logical delivery increments, not rigid waterfall; specs, tests and binding smoke builds evolve in every phase. Start implementation with foundation. Prioritize Flutter feature completeness and test other bindings from foundation. P4 includes mandatory pruning; P8 hardens rather than introduces it. Do not start production network publication before the relevant security and discovery gates close.

## Repository structure (proposed)

Proposed repository name: `veispace`. Use the VeiSpace brand consistently in project documentation and release materials. Exact published crate and SDK identifiers remain subject to release validation.

```text
/
  Cargo.toml                 # workspace, pinned dependency policy
  Cargo.lock                 # reproducible application/example CI resolution
  rust-toolchain.toml
  AGENTS.md                  # coding agent contract
  README.md
  crates/
    core/                    # public API + orchestration, one active identity
    model/                   # IDs, errors, metadata, configuration
    protocol/                # CBOR structures, validation, version registry
    security/                # identities, auth reducer, suites, key envelopes
    replication/             # outbox, sync, discovery, repair, GC
    storage/                 # focused TableStore adapter, transaction boundary
    transport-veilid/        # Veilid network and capability adapter
    document/                # Loro guarded adapter
    objects/                 # compression, manifest/chunk storage
    test-support/            # simulated network, clock, fault injection
  bindings/
    uniffi/                  # Swift + Kotlin shared bridge
    swift/
    kotlin/
    wasm/                    # wasm-bindgen, TS wrapper
    flutter/                 # Dart package, native/web bridge
  examples/
    rust-local/
    web-notes/
    flutter-notes/            # same profile/schema as web-notes
  docs/                      # this package
  protocol/                  # CDDL, version registry, canonical wire vectors
  tests/                     # conformance, cross-SDK, live network, crash
  fuzz/
  ci/                        # scripts, release tooling and dependency checks
  LICENSE-MIT
  LICENSE-APACHE
  NOTICE                     # as needed; third-party attribution
```

This layout is not mandated to use one crate per concern; consolidate modules initially where it reduces compile/feature complexity. Avoid premature abstraction; core must not depend on binding crates. Keep dependency direction acyclic: model -> protocol/security/document/object adapters -> replication/orchestration -> SDK. Feature flags cannot disable authentication in production. Test-only simulated transport/storage must not be selectable by untrusted production configuration.

## Delivery sequence and acceptance gates

### Phase 1 — Foundation (P1)
- P1.1 Create workspace, lint/format/check workflow, pinned Rust toolchain, build targets and documented local dev commands. Add common error/ID/config types and internal adapter interfaces. Evaluate Veilid mock API and virtual-network facilities; implement only missing test doubles and clock simulation.
- P1.2 Integrate pinned Veilid startup/attach/detach and TableStore transaction and ProtectedStore capability tests; exercise Loro local document import/export. Verify DHT subkey/record boundary, record derivation, default privacy, native watch/flush/deferred queue/rehydration and transaction semantics in adapter tests. No production secret/content publication yet.
- P1.3 Add browser WASM build/runtime smoke test using actual browser storage and supported Veilid initialization. Add Swift/Kotlin bridge stub, TypeScript wrapper, Flutter Rust Bridge-generated native and web minimal async smoke call. Use native and WASM entropy checks and portable executor/timer abstractions.
- P1.4 Dependency and license inventory, reproducible CI build matrix, versioned docs and spec gates. Validate platform constraints as part of implementation, not separate feasibility project.
- Exit: native/WASM builds and tests pass; minimal binding calls run; actual dependency capabilities/versions documented; G0 closed or explicitly blocking unsupported target; no false platform support claims.

### Phase 2 — Local collaboration (P2)
- P2.1 Engine lifecycle, one identity namespace, local Space/document catalog, immutable profile IDs and metadata, Loro guarded transaction adapter. Use isolated local test identity or explicit local-only bootstrap, never issue unsigned shared authority.
- P2.2 Atomic document state + pending outbox transaction, restart restoration, simple metadata listing/filtering and derived lookup, typed reference resolution, post-commit reactive subscriptions.
- P2.3 Local attachment staging/streaming, explicit lifecycle/tombstones, quota reporting, original bytes retained, no app-level graph or relationship inference.
- Exit: offline create/read/edit/delete, crash/restart, metadata query and subscriptions pass on native/browser and binding smoke targets. Document-level atomicity demonstrated; initial G5 durability portion closed. Test data never silently becomes a production unsigned network object.

### Phase 3 — Identity and cryptography (P3)
- P3.1 Close G1 design: canonical CBOR profile, ID derivation, reviewed Veilid-native classical suite and key-envelope construction, mnemonic, nonce and transcript; select libraries; golden vectors and negative tests.
- P3.2 Root creation/recovery seed handling, device credentials and initial root authorization, platform key handles, signed auth operations. Implement sequential identity registry and Space authorization state-machine skeleton and G2 invariants before network usage.
- P3.3 Epoch/object/key-envelope primitives, signed encrypted object manifest, adaptive compression and chunk framing; strict parser and size limits. Use local/test transport only until discovery/auth gates permit network data.
- Exit: root private key absent from routine persistent state; required Veilid-native signatures enforced; AEAD/context/nonce/vector tests native/WASM; approved security construction reviewed, no silent downgrade.

### Phase 4 — Distributed replication (P4)
- P4.1 Close G3 physical record and discovery design for initial and dynamic writer bootstrap; implement per-device streams and independent replica locators. Record size accounting, signature/writer separation, bounded discovery.
- P4.2 Immutable object pipeline, chunk packing and flat bounded manifests, resumable DHT fetch/put, no direct content transfer initially. Use only authorized test Spaces/controlled identities until G2/G4 complete.
- P4.3 Minimal durable application outbox, native Veilid deferred write/flush/watch/maintenance where suitable, authorization before publication, authenticated Loro provenance/frontier exchange, import/persist/ACK, status and retry. Implement mandatory causal checkpointing, shallow snapshot validation, local pruning, obsolete DHT retirement and crash-safe GC with G5. Simulate partitions and live sequential exchange.
- Exit: native/browser exchange verified encrypted objects; sequential offline/online, tamper, resume, causal checkpoint and actual local history reclamation tests pass. No permanent network persistence promise.

### Phase 5 — Shared Spaces (P5)
- P5.1 Close G2: signed sequential membership and epoch revisions, one Owner and one designated device, explicit transfer/recovery, exceptional forks, identity revocation and concurrent content provenance. Test delivery permutations and predecessor/issuer validation.
- P5.2 Contact cards, targeted invitations and generic approval workflow; G4 invitation design including expiry/replay and asynchronous admission/key provisioning. Online admin check without requiring peer presence.
- P5.3 Implement role and admin-device enforcement, membership changes and rekey, ownership/admin transfer, outbox reauthorization, replicated lifecycle and full-replica ACK tracking.
- Exit: two or more users share and edit independently; only designated admin can mutate membership. Transfer/recovery/fork and recipient exclusion tests pass; no new publication under known revoked keys.

### Phase 6 — Device management and Private User Space (P6)
- P6.1 Automatic encrypted Private User Space, profile/contacts/membership refs, independent security records. Authenticated device-linking flow and new-device full replication.
- P6.2 Single identity admin registry; signed link approval, targeted revocation, planned transfer and root reset; fork quarantine, affected Space rekey, distinct device identities and streams. Validate dynamic discovery through device churn.
- Exit: multi-device link across platforms, targeted revocation and root reset; ordinary devices cannot link/revoke other devices, inherited content permissions but no automatic admin designation, no implicit cross-app authorization, no root seed persisted in Private User Space.

### Phase 7 — Recovery (P7)
- P7.1 Close G3/G4 archive/device-supplied discovery bootstrap, known freshness and recovery semantics; no automatic recovery records or phrase-only network discovery.
- P7.2 Root reset (fresh device auth epoch), explicit administrative takeover for Spaces still owned, private and shared rekey coordination, restore available identity/membership/key state without revived revoked permissions or transferred ownership.
- P7.3 Standard streaming TAR archive export/restore using an established library; explicit plaintext/key warning, no root seed or reusable device private credentials, local content/pending edits and necessary keys, bounded staged restore and data-only vs phrase identity-reset flows; corrupt/malicious archive and crash cases.
- Exit: archive + phrase recovery with original devices unavailable; phrase-only identity recovery without promised data access; missing-record explicit degraded failure, unencrypted archive roundtrip, prior devices rejected after learned reset. No guarantee that unavailable data is recoverable.

### Phase 8 — Resilience and resource management (P8)
- P8.1 Validate native Veilid watches, rehydration, deferred queues and default participation/lifecycle; minimal budgeted application repair for uncovered object/dependency gaps. No presence or custom network resource scheduler.
- P8.2 Harden and stress-test G5 checkpoint/GC already implemented in P4: tombstone non-resurrection, stale-device rebuild, recovery copies, crash-safe journal and retention pressure. Verify local reclamation and obsolete DHT retirement at scale.
- P8.3 Native retries plus bounded application-level dependency/intent recovery and fault isolation, local diagnostics/redacted export, long-running stress, storage/battery/throughput profiling. Tune provisional limits with measured evidence; raise ADR for changed product policy.
- Exit: no silent loss under injected crashes, missed chunks repaired, 30+ day simulated rebuild preserves pending work, GC cannot remove live references, pause/resume and default privacy failure behavior verified.

### Phase 9 — Flutter-first production SDK and broader binding compatibility (P9)
- P9.1 Finalize common API and stable errors; complete Flutter native/web reactive, streaming and lifecycle contracts first. Maintain Swift/Kotlin and TypeScript smoke wrappers and track future parity.
- P9.2 Reference apps using one shared notes profile (Flutter + TS web) to demonstrate cross-app/device interoperability; Rust example for direct API. Packaging artifacts and integration instructions for each platform.
- P9.3 CI cross-SDK conformance with live/simulated network, typed/Unicode/64-bit/streaming tests. Browser lifecycle, quota, private routing and dependency limits documented; no mandatory push or central service.
- Exit: feature-complete Flutter native/web passes semantic and platform tests. Rust and other binding smoke/interoperability tests remain passing; full Swift/Kotlin/TypeScript parity is a subsequent release milestone, not a Flutter-preview blocker. No support claim for untested targets.

### Phase 10 — Production readiness (P10)
- P10.1 Close G6 protocol version freeze: registered CDDL, suites, canonical transcripts, compatibility and migration rules, public positive/negative vectors and independent decoding.
- P10.2 Security audit, review threat model and dependency vulnerabilities, resolve release-blocking findings, performance/load/mobile profiling, supply-chain and license review including Veilid and bridge deps.
- P10.3 Reproducible signed releases, SBOM, notices, supported-platform table, vulnerability disclosure process, developer docs and upgrade/recovery guide. G7 approval before production.
- Exit: reviewed and tested protocol version, documented limitations and supported builds, conformance fixture release, audit/remediation evidence and distribution compliance.

## First implementation sprint (ordered; no calendar estimate)

1. Create repository skeleton and root AGENTS.md; copy documentation into it unchanged as architecture baseline. Add architecture status and open-gate issue labels.
2. Pin toolchain/deps via actual resolved builds. Establish native and wasm build CI; add minimal Loro and Veilid adapter startup tests; record exact versions, license SPDX and support status.
3. Create single-identity engine config and local persistence adapter; reuse upstream test infrastructure when suitable and add thin deterministic transport/crashable store doubles only as needed. Establish native and browser test runner.
4. Add Swift/Kotlin UniFFI, TypeScript wasm-bindgen and Flutter Rust Bridge native/web smoke calls to same Rust function. Record toolchain requirements and any unsupported build, no fake implementation.
5. Implement local Space/document creation and guarded durable transaction with outbox and restart test; make first reference example show local-only operation. No network publication of unreviewed content/security records.
6. Produce G1/G2/G3 design proposals in parallel with local slice; review exact pinned Veilid APIs, write tests that falsify assumptions. Open blocking issues with evidence rather than changing approved policy.

## Definition of done for any work item

Linked ADR/requirement and relevant gate; code and docs updated together; deterministic tests for success/failure; formatting/lint and applicable native/WASM/bridge checks pass; no secrets/production telemetry; errors and resource bounds documented; migrations/backward compatibility assessed; open issues explicitly recorded; review evidence attached. Do not label placeholders as completed features. A production release requires G7 regardless of phase completion.

### Milestone 1 implementation record

See [foundation implementation and evidence](12-foundation.md) for the local
document slice, exact dependency selection, executed checks and outstanding
gates. The release acceptance criteria above still apply.

### v0.3.1 ordering

Qualify local commits and writer ownership under ADR-052 during P1/P2. Resolve C62 jointly under G2 and G5 before implementing the P4 publisher. Apply the G0 dependency-update rule on every change to the locked dependency set.
