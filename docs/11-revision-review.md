# VeiSpace — Architecture review disposition and v0.2 change record

Date: 2026-12-06. Supersedes conflicting v0.1.1 wording. Original ADR numbers remain stable; changed ADRs are marked or explicitly qualified in the register. This is a revised architecture baseline, not a frozen wire protocol or audited implementation.

## Approved revisions

| Change | Adopted policy | ADRs / affected areas |
|---|---|---|
| R01 / R04: simplify authority | Exactly one Owner user and one administrative device per Space. Sequential signed revisions; planned device and ownership transfers; root-authorized emergency takeover. No automatic surviving Owner. | 2–4, 10–12, 18, 20, 27–30, 32 |
| R08: no secondary data plane | Veilid alone for both DHT exchange and direct peer optimization. No separate storage-peer service, permanent backup expectation or mandatory backend. Portable encrypted backups may be stored outside Veilid by user/app. | 5, 13, 15, 31, 34, 36 |
| R10: full replication retained | All live content on every eligible device; no selective replication. Attachment maximum 5 MiB original bytes; apps may set lower limits. Other existing limits remain provisional. | 7, 8, 34, 45 |
| R12: mandatory history pruning | Implement causal checkpointing, actual local logical storage reclamation and obsolete DHT retirement in initial replication. Retain the 30-day operational horizon, safe causal dependencies and pending work; no permanent erasure promise. | 1, 14, 18, 36, 46 |
| SDK delivery | First feature-complete SDK is Flutter, native and web; one Rust implementation. Preserve compatibility and smoke tests for Swift, Kotlin, TypeScript and native/WASM; broader wrappers follow. | 21, 51 |

## Practical implications of single-device authority

An Owner can have several approved devices. All have normal content rights; only the designated device has Space administration rights. Ordinary collaboration continues when the admin device is offline. Other devices cannot issue invitations, membership revisions or epoch rotations on its behalf. A designated admin can transfer that capability, or transfer ownership to a successor user/device. The current Owner's root recovery authority can recover a lost admin, subject to validated ownership continuity. Revoking the admin never implicitly promotes another device. A known revoked key requiring rotation can pause affected publication until rekey; local edits remain available. This is an intentional availability/security trade-off. Emergency recovery, transfers, or a compromised admin can still cause conflicting histories. No globally current state or irrevocable disclosure guarantee exists.

## Review recommendations still open or not adopted

| Review ID | Status / next action |
|---|---|
| R02 | Open: stable identity and writer discovery remains G3; validate early in implementation. |
| R03 | Open: authenticated Loro operation provenance and checkpoint trust remain G2/G5 design gates. |
| R05 | Open: investigate established cryptographic constructions and relevant research; no new dependency or change to approved hybrid policy. |
| R06 | Partially adopted: explicit Space admin capability separated from ordinary collaboration. Separate identity-device delegation policy remains unchanged; further restrictions require approval. |
| R07 | Open: root compromise and identity migration; phrase-based takeover is not a solution to root compromise. |
| R09 | Open: logical object identity is already separate from locators; transport-independent fragmentation changes require approval. |
| R11 | Open: PQ rollout and exact suite remain G1; no downgrade or removal of approved hybrid requirements. |
| R13 | Open: historical key exposure and recovery protection; current policy retained, safe key pruning required. |
| R14 | Open: platform security and durability limits require validation and clear SDK documentation. |
| R15 | Open: community governance and public RFC model; lightweight internal boundaries retained. |
| R16 | Partially adopted: Flutter-first and mandatory pruning sequencing; further roadmap or release-scope changes require approval. |

Separate storage peers and selective attachment replication were specifically declined. Single-administrator authority reduces routine multiwriter conflicts; it does not eliminate the need for a reviewed transition state machine, recovery bootstrap, authenticated key distribution or causal content validation. The remaining review recommendations are not silently approved by this revision.

## Implementation gates affected

- G2: validate sequential revisions, transfer/acceptance, fresh recovery generation, identity revocation, fork/recovery precedence, stale-prefix handling and CRDT provenance. Do not select an arbitrary winner for conflicting signed histories. Proposed fail-closed behavior is recorded pending exact design review.
- G3/G4: demonstrate dynamic discovery and phrase-only recovery with original device absent, including admin transfer and revocation. Specify targeted invitation preauthorization without requiring admin online at redemption; never let a recipient mint arbitrary admin revisions. Backup files are separate from network retention.
- G5: validate Loro shallow snapshots and causal pruning, checkpoint/ACK policy, local reclamation and DHT retirement; measure storage pressure. Do not silently drop unsubmitted work or live dependencies. Define bounded behavior when safe pruning is temporarily impossible.
- G0/G6/G7: keep platform compatibility evidence; feature-complete Flutter-first release requires applicable tests, reviewed protocol and security gates, no unsupported parity claims.

Proposed implementation details (generation encoding, successor proof, rekey pending API, checkpoint policy and CDDL) remain provisional. This review record adds no new architecture decisions beyond the approved changes and their explicit consequences.
