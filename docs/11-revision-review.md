# VeiSpace — Architecture review disposition and v0.3 change record

Baseline v0.3.0 supersedes v0.2.0. All 51 ADR identifiers remain stable. This record distinguishes approved changes, interpretation of broad simplification feedback, and proposed implementation choices. No protocol freeze or validated dependency build is claimed.

## Retained v0.2 decisions

One Owner and one designated Space administrative device, explicit planned transfers and root-authorized emergency takeover; ordinary devices retain content access only. Veilid is the sole networking/data plane, with temporary asynchronous storage, mandatory full replication and 5 MiB hard attachment ceiling. Mandatory causal local history pruning and retirement of obsolete DHT records from initial replication, independent user-managed backup destinations, Flutter-first feature delivery and cross-platform compatibility remain.

## v0.3 approved directions

| Review topic | Disposition | Affected ADRs |
|---|---|---|
| Section 3: cryptography | Veilid-native application-layer cryptography initially; no separate hybrid PQ implementation. Review migration when Veilid supports PQ. Initial releases classical, not quantum resistant. | 9,10,28,32 |
| Section 6.2: backup | Existing archive library, no VeiSpace encryption/password/KDF. Storage security user/application responsibility. | 5,15,17,31 |
| Section 6.3: Flutter | Prefer Flutter Rust Bridge for generated Dart native/web bindings, same Rust core. | 51 |
| Section 7: auxiliary features | Defer presence and direct content transfer, basic metadata and references, simplified status, one targeted revocation policy, Veilid defaults/lifecycle, threshold compression, reuse upstream testing. | 15,16,24–26,29,35,37,42,44,47,49 |
| Section 8: identity and recovery | One designated identity admin device, sequential registry, explicit transfer and root reset; archive/device-based recovery, no automatic network-based recovery record directory. | 4,5,19,28–31 |

The section 7 and 8 approvals were broad; the concrete choices in the table are the working interpretation. Identity administration and Space administration are independent designations and need not be held by the same device. Ordinary devices can initiate a link request, not approve it. A recovery phrase can restore identity authority but does not restore membership discovery, keys or content by itself. A standard archive excludes the root seed and reusable private device/writer keys; this is a conservative implementation decision. Archives can contain plaintext and necessary Space keys, so exposure has real confidentiality consequences. No backup encryption is implemented in VeiSpace.

## Implementation preferences, subject to evidence

| Item | Preferred approach / boundary |
|---|---|
| S01–S04 | Native Veilid DHT transactions where supported and appropriate, DFLT records, watch/flush/deferred writes/inspection/rehydration, TableStore and ProtectedStore. Validate exact pinned APIs, transaction guarantees and deferred-write handling. Do not equate transport finality with authority. |
| S05 | Veilid cryptographic services only where suitable; a missing reviewed key-envelope/KDF capability is a design gate, not permission to invent one. |
| S06–S07 | Native Loro import/export, frontiers, shallow snapshots and subscriptions. Candidate Loro Space catalog for non-security metadata, subject to authenticated lifecycle validation. |
| S08 | Flat bounded manifests, opaque immutable objects, fixed chunks, whole-object reuse only; hierarchical manifests only if validated limits require them. |
| S09 | Standard TAR archive (`tar` candidate); safe bounded restore and external security. |
| S10 | Flutter Rust Bridge preferred; exact version and browser compatibility pending. |
| S11–S15 | Adopt defaults and simpler identity/recovery/auxiliary scope as above; use upstream test facilities where suitable. |

These implementation choices implement the user's simplification direction; exact dependencies and record layouts are not frozen or separately verified. Prefer upstream mechanisms over duplicate implementations. Keep thin application-specific code for signed authorization, current epoch selection, Loro actor/snapshot provenance, causal checkpoints, durable publication intent, discovery, dependency fetching, ACKs and safe archive restore.

## Remaining review/design gates

- Stable writer discovery for active synchronization and archive/device bootstrap remains open; phrase-only network discovery removed.
- Single identity and Space admin models still require exceptional fork, clone, recovery, transfer and rekey rules. Root reset must not reverse transferred ownership.
- Authenticated Loro actor/snapshot provenance and mandatory safe pruning remain essential.
- Exact classical suite, native key-envelope composition, identity derivation and future PQ migration need review. No initial quantum-safe claim.
- Platform storage and native DHT transaction/deferred queue semantics require real tests; no global finality or guaranteed persistence.
- Root compromise and identity migration, history key minimization, upstream/community governance and license compliance remain open. No secondary data plane, selective replication, permanent DHT backup or mandatory hosted service.

See G0–G7 and the conformance backlog. A release must not claim security or interoperability without evidence.
