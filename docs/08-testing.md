# VeiSpace — Testing and conformance strategy

Approved approach: comprehensive automated testing (ADR-049); no proof or security guarantee implied by passing tests. Independent security review before production. All test fixtures use synthetic identities and content, never real recovery phrases or user data.

## Layers and execution cadence

| Layer | Scope | Cadence |
|---|---|---|
| Unit | Serialization, role checks, key handles, object sizes, retries, indexes | Every change |
| Property | Sequential authority validation and causal content admission, Loro convergence, idempotency, GC reachability | Every change; larger seeded runs nightly |
| Integration | Engine, TableStore, object, network adapter, binding APIs | Every change on native/browser subset; full matrix release |
| Network simulation | Loss, duplication, reorder, partitions, DHT eviction, churn, clock skew | Every change for core; stress nightly |
| Fault/crash | Every transaction and transfer boundary, restart and migration | CI and release |
| Fuzz | CBOR/CDDL, bounded manifest entries, Loro import boundary, backup, decompression | Continuous/periodic budgeted runs; retain corpus |
| Live network | Real public Veilid sequential peer sessions, direct/private routes, repair | Controlled scheduled smoke/release; do not flood public DHT |
| SDK conformance | Same semantic scenarios through Rust, Swift, Kotlin, TS, Flutter native/web | Smoke each change; full matrix for each released SDK |
| Security review | Threat model, suite, key management, authorization and dependency review | At design gates, before production and significant upgrades |
| Performance | CPU, memory, storage, network operations/bytes, battery, commit/replication latency | Baseline each phase and regression/release |

## Harness design

Simulated network is an internal adapter, not production plugin. Model DHT record ownership/schema and bounded subkeys, eventual visibility, eviction, stale/partial reads, duplicated/corrupted data, independent writer clocks, private-route failure, loss of all online peers and restart. Inject deterministic PRNG seeds, virtual clocks, scheduling permutations and fault points. Simulated store supports failure before/after durable transaction, quota, partial stages and corruption; use real TableStore tests to validate model assumptions. Persist failing seeds and minimized traces (no secrets). Do not use network consensus as oracle for app authorization.

## System invariants (machine-testable target properties)

| ID | Invariant | Scope / qualification |
|---|---|---|
| INV-01 | Same valid causal operations and dependencies -> same materialized security state and compatible Loro state | After reconciliation, independent of delivery order; security reducer rules frozen at G2 |
| INV-02 | No operation admitted without valid signatures, authorized device and role in required causal context; admin revisions additionally require designated authority | Concurrent published revocation semantics defined at G2; not instant global enforcement |
| INV-03 | Known removal/revocation prevents future unauthorized publication and new key distribution | Old disclosed keys/content not revoked retroactively; unknown partitioned state may be stale |
| INV-04 | Every successful local commit survives crash within documented storage guarantee or surfaces explicit corruption/recovery | No silent discard; device loss/eviction outside guarantee |
| INV-05 | Deleted incarnation cannot resurrect from concurrent/stale updates or compacted history | Checkpoint/tombstone proof retained |
| INV-06 | Every active nondeleted Space has exactly one Owner and one designated administrative device in accepted authority state | Unresolved forks block dependent admin effects; transfer/recovery continuity tested at G2 |
| INV-07 | Unknown mandatory protocol/suite/format blocks unsafe import/publication | No silent downgrade or loss of local state |
| INV-08 | ACK only after validated durable local persistence | Never ACK staging bytes or network receipt alone |
| INV-09 | Same object ID resolves to authenticated immutable bytes; repair cannot create authority | Hash, AEAD, author proof and context validated |
| INV-10 | GC never removes a chunk required by retained live object or mandatory checkpoint; safely obsolete local history is reclaimed and obsolete DHT records are not repaired | Crash-safe mark/sweep, dependency and reclamation tests |
| INV-11 | App schema metadata and raw Loro access cannot bypass core authority/persistence | Permissions checked for all SDK paths |
| INV-12 | Full replication status implies exact known eligible device coverage, not just DHT publication | Unknown coverage/freshness explicit |
| INV-13 | Logs/diagnostics/record outer metadata never leak forbidden plaintext/secrets | Test sentinel names, keys, payloads, invite tokens |
| INV-14 | Root reset and recovered device do not reuse prior device credentials/actors | Prior epochs rejected once known; root seed not daily persisted |
| INV-15 | Veilid default privacy is not deliberately weakened or silently downgraded | Unsupported path yields explicit blocked/error state |

Additional v0.3 invariants: exactly one accepted identity administrator per user; ordinary linked devices cannot authorize/revoke peers or transfer authority. Native deferred transport writes must not bypass reauthorization or imply network publication. Archive restore is staged, never trusts unsigned metadata as authority and never reuses prior device credentials; root seed is excluded from archive, and phrase alone does not promise data recovery. No initial PQ protection is claimed. Prefer upstream Veilid mock/virtual-network facilities where compatible; add only thin missing simulations. Test actual native transaction, watch, flush, cancellation, rehydration and privacy semantics rather than infer them from API names.

## Cross-platform matrix

| Runtime | Required tests |
|---|---|
| Rust Linux/macOS/Windows | Unit/property/fuzz as supported, local storage, live network, CLI example |
| iOS/iPadOS + Swift | Physical/simulator lifecycle, secure store, persistence, async events, network |
| Android + Kotlin | Device/emulator lifecycle, secure store, persistence, async events, network |
| TypeScript browser WASM | Chromium/WebKit/Gecko supported versions, IndexedDB, quota, page termination, crypto and interop |
| Flutter native | Android/iOS/macOS/Windows/Linux supported targets, bridge generation, streams, cancellation, lifecycle, large attachments |
| Flutter Web | JS and supported Dart-WASM build modes with Rust WASM core; browser parity, IndexedDB, crypto and cross-SDK sync |

Use supported-platform versions documented at release; CI availability of macOS/device runners is a dependency, not an excuse to claim untested support. Browser-specific transport/relay constraints and privacy-route behavior tested explicitly. SDK smoke tests from Phase 1; complete Flutter native/web semantic coverage with each feature. Other SDK parity follows their release schedule. Reference scenario: Rust/TS/Flutter/Swift/Kotlin all consume same protocol fixture and compatible app profile, no independent security implementations.

## Conformance suite

Publish canonical CBOR bytes, invalid encodings, suite/ID derivation vectors, signatures/AEAD/key envelopes, object manifests/chunks, version compatibility and exact reducer/CRDT expected states. Use deterministic synthetic secrets only in test fixtures, never production randomness. Include machine-readable metadata (protocol/suite/format version, test ID, inputs, expected outcome). A fixture generator is not its own independent oracle: verify vectors with independent implementation/review where feasible, and compare actual Loro native/WASM outputs. [conformance-cases.md](../tests/conformance-cases.md) is the initial scenario backlog; it is not an implemented executable suite. Freeze exact wire vectors at G6 after G1/G2/G3. No invented passing results.

## Measurements and release criteria

Measure p50/p95 local transaction latency, time to first verified document and full live replica, bytes and DHT operations per MiB, CPU/RSS/WASM heap, attachment throughput, repair traffic, local storage overhead, idle/background activity, battery impact on real mobile targets. Use synthetic 1/5 MiB attachments and 5 MiB + 1 byte rejection, growing notes/task docs and spaces near provisional limits, varied member/device counts, offline duration and network loss. Record device/browser, build/dependency version, network conditions and sample size. Set numeric regression budgets after baseline rather than inventing performance guarantees. Release requires all applicable invariants and conformance tests passing, no unresolved high-severity security defects, platform support evidence, documented limits, G7 review and licensing clearance.

## v0.3.1 evidence record

For each platform/backend combination record four outcomes independently: build, bridge call, application restart with exact restored content, and production credential-backend operation. Use passed, failed, blocked or untested, with versions and configuration. Distinguish orderly shutdown, abrupt process exit, injected backend failure and power loss in durability results. Record quota and eviction separately. For dependency updates, rerun the locked build, binding generation and both restart paths against the candidate lockfiles. See C59–C63 for the acceptance oracles.
