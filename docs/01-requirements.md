# VeiSpace — Product and technical requirements

Status: baseline derived from approved decisions. IDs are proposed traceability identifiers.

## Scope and user journeys

The library is infrastructure, not an end-user task manager. A consuming app defines its profile, schema, screens, application logic and device security UX. Example journeys: (1) create a private task list on a phone offline; edit and commit without network; (2) connect later and invite a collaborator who accepts while the original device is offline, if required records remain available; (3) both edit independently, reconnect and converge; (4) link a new laptop using an existing device and receive all live content; (5) remove a collaborator or lost device and rotate future keys; (6) recover identity and available data with a phrase or encrypted backup; (7) resume after a crash or 30+ days offline without silently losing unsent work.

## Functional requirements

| ID | Requirement and acceptance intent | ADR |
|---|---|---|
| FR-01 | Create/open an identity, generate recovery phrase, generate separate device credentials; daily operation does not require root secret. | 4,5,28 |
| FR-02 | Link device explicitly, authenticate request, inherit current memberships, transfer necessary keys and all live content. | 4,19,29 |
| FR-03 | Restore through trusted device, phrase + available records, or encrypted portable backup; fresh device identity, root-reset semantics on root recovery. | 5,28–31 |
| FR-04 | Private User Space for profile, contacts, membership refs, key material and security proofs, replicated only to authorized devices. | 19 |
| FR-05 | Create Space with immutable profile, mutable display name, app metadata and version information. | 6,22,23,48 |
| FR-06 | Owner, ReadWrite, Read roles; enforce mutations by user role plus authorized device; no field-level permissions. | 2,11,27 |
| FR-07 | Contact cards, targeted invitations and generic approval-required links/QR; expiry and revocation when configured; no plaintext key in link. | 20 |
| FR-08 | Administrative mutations require network availability and retrieval of available security state; no concurrent peer presence requirement. | 3 |
| FR-09 | Offline create/edit/read/delete independent Loro documents; atomic local commits; app-owned cross-document invariants and schemas. | 6,21,22,41,46 |
| FR-10 | Store, stream, retrieve, list and explicitly delete immutable binary attachments; full local replication, resumable transfer. | 7,34,45 |
| FR-11 | Use typed references, local metadata queries and subscriptions; enforce access, no implicit relationship management. | 42–44 |
| FR-12 | Publish and fetch authenticated encrypted records through DHT; direct transport is an optimization, same bytes and validation. | 13,15,34 |
| FR-13 | Automatic foreground sync, best-effort background, manual pause/resume/retry; persistent outbox, resource budgets. | 16,37,47 |
| FR-14 | Converge valid Loro updates and deterministic membership state under duplication, reordering and partitions; reconcile conflicting epochs. | 11,12,27 |
| FR-15 | Full replica of all live Space data on every eligible device; per-device persisted ACKs and status; missing data surfaced. | 7,24 |
| FR-16 | User/device revocation, role change and rekey; concurrent security conflicts fail closed subject to surviving Owner policy. | 10–12,27,29,30 |
| FR-17 | Reauthorize offline pending changes, preserve blocked work locally; 30-day horizon triggers rebuild, no automatic membership expiry. | 1,12,14 |
| FR-18 | Explicit shared deletion, tombstones, checkpoint and safe GC; leave is separate from delete. | 14,18,45 |
| FR-19 | Proactive cooperative repair of authenticated records and objects with local replicas; all roles can repair without creating content. | 13,36 |
| FR-20 | Optional E2EE presence with TTL, disabled by default; never required for correctness. | 26 |
| FR-21 | Private routing policy default; Performance explicit; no silent privacy downgrade. | 25 |
| FR-22 | Adaptive lossless compression and maximum-capacity fixed chunks; application receives original bytes. | 34,35 |
| FR-23 | Stable structured errors, state subscriptions, redacted local diagnostics; no built-in telemetry. | 24,39,43,47 |
| FR-24 | Compatible protocol evolution with explicit breaking upgrades and crypto agility; app owns app-schema compatibility. | 22,32,33,48 |
| FR-25 | Contribute to public network according to platform capability and budget; no app-operated mandatory server. | 37 |

## Permission matrix

| Operation | Owner | ReadWrite | Read |
|---|---|---|---|
| Read/replicate live Space content, acknowledge, repair verified objects | Yes | Yes | Yes |
| Edit Space display name / app metadata, create/edit/delete documents and attachments | Yes | Yes | No |
| Invite/admit/remove users, change roles, rotate shared keys, upgrade protocol | Yes | No | No |
| Delete shared Space | Yes | No | No |
| Link/revoke own devices (identity-level, separate from Space role) | Yes | Yes | Yes |
| Leave own membership | Yes, last-Owner guard | Yes | Yes |
| Export local data/backup as available | Yes | Yes | Yes |

The matrix is a proposed operational interpretation of roles; exact authorization of self-leave, device rekey by non-Owners and maintenance certificates must be frozen at G2. Repair never authorizes a new content operation. Read permissions cannot prevent copying already decrypted data.

## Non-functional requirements

| ID | Requirement | Evidence required |
|---|---|---|
| NFR-01 | No app-specific central account, database, mandatory relay or push dependency. | Two-device asynchronous live-network test; document public network bootstrap and browser transports. |
| NFR-02 | Application-layer E2EE for content and sensitive metadata; authenticated operations and key distribution; hybrid PQ where viable. | Security design review, vectors, adversarial tests, independent audit before production. |
| NFR-03 | Local commits independent of network, crash recoverable within underlying durability constraints. | Fault injection before/after commit and ACK, native/browser restart tests. |
| NFR-04 | Rust native and browser WASM builds from foundation; Swift, Kotlin, TypeScript, Flutter/Dart (native + web) equivalent capabilities. | CI matrix and cross-SDK scenario tests; no native-only shortcut in core. |
| NFR-05 | Bound untrusted parsing, decompression, memory, object sizes, retries, transfer concurrency, retained diagnostics. | Limit tests and mobile/WASM profiling; no unbounded allocation from network input. |
| NFR-06 | Content converges when valid operation set and dependencies are the same; security state deterministically converges. | Property/permutation tests; Loro interoperability and security reducer tests. |
| NFR-07 | No silent data loss or privacy/crypto downgrade; actionable degraded/error state. | Negative tests, explicit recovery copies and upgrade gates. |
| NFR-08 | Portable versioned protocol, deterministic CBOR, public conformance fixtures, permissive distribution intent. | Independent decoder fixtures, CI license inventory, reproducible releases. |
| NFR-09 | Battery, metered network and storage awareness; no mandatory background execution. | Resource policy tests on real phones and browsers, published measurements. |
| NFR-10 | No plaintext content, private keys or recovery secrets in logs; no automatic external reporting. | Diagnostic leak tests and network inspection. |

## Proposed limits (ADR-008)

| Resource | Default | Protocol ceiling (provisional) |
|---|---:|---:|
| Attachment original bytes | 5 MiB | 25 MiB |
| Loro document | 2 MiB | 10 MiB |
| Live logical Space content | 50 MiB | 250 MiB |
| Active members | 20 | 100 |
| Active devices per Space | 50 | 250 |

Define precise logical versus stored size, compression accounting, history overhead, concurrent admission/size-limit conflicts and local quota behavior before enforcing wire limits. Configured soft limits must not cause replicas to disagree on the validity of already accepted operations. Proposed behavior: locally refuse new growth beyond known limits, retain remote accepted operations or surface an explicit blocked/incomplete state; never truncate valid data. Hard limits apply to safely decoded inputs. Space size must not be confused with DHT record size. No performance numbers are yet validated; benchmark rather than invent throughput or battery SLAs.

## Out of scope

Custom CRDTs, custom public network, mandatory central services, multi-identity simultaneous operation, additional on-device encryption layer, per-field/document ACLs, selective replication, distributed cross-document transactions, semantic relationship engine, general query engine, persistent notification history, application schema governance, external telemetry, permanent network storage or cryptographic erasure of data already disclosed. No production claim until review and validation.
