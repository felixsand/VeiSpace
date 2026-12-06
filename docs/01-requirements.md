# VeiSpace — Product and technical requirements

Status: baseline derived from approved decisions. IDs are proposed traceability identifiers.

## Scope and user journeys

The library is infrastructure, not an end-user task manager. A consuming app defines its profile, schema, screens, application logic and device security UX. Example journeys: (1) create a private task list on a phone offline; edit and commit without network; (2) connect later and invite a collaborator who accepts while the original device is offline, if required records remain available; (3) both edit independently, reconnect and converge; (4) link a new laptop using an existing device and receive all live content; (5) remove a collaborator or lost device and rotate future keys; (6) recover identity and available data with a phrase and available archive or authorized device; (7) resume after a crash or 30+ days offline without silently losing unsent work.

## Functional requirements

| ID | Requirement and acceptance intent | ADR |
|---|---|---|
| FR-01 | Create/open an identity, generate recovery phrase, generate separate device credentials; daily operation does not require root secret. | 4,5,28 |
| FR-02 | Designated identity administrator approves explicit device links; inherit content rights, never either administrative designation automatically. | 4,19,27,29 |
| FR-03 | Restore through authorized linking or root phrase plus available device/archive data; unencrypted archive; fresh credentials and explicit root-reset semantics. Phrase alone does not rediscover Spaces. | 5,28–31 |
| FR-04 | Private User Space for profile, contacts, membership refs, key material and security proofs, replicated only to authorized devices. | 19 |
| FR-05 | Create Space with immutable profile, mutable display name, app metadata and version information. | 6,22,23,48 |
| FR-06 | Exactly one Owner user and one designated administrative device per active Space; Owner’s other devices have ReadWrite content rights; ReadWrite and Read roles retained. | 2,11,27 |
| FR-07 | Contact cards, targeted invitations and generic approval-required links/QR; expiry and revocation when configured; no plaintext key in link. | 20 |
| FR-08 | Space and identity administrative mutations require the appropriate designated device, Veilid connectivity and available security state; no concurrent peer presence requirement for routine changes. | 3,27 |
| FR-09 | Offline create/edit/read/delete independent Loro documents; atomic local commits; app-owned cross-document invariants and schemas. | 6,21,22,41,46 |
| FR-10 | Store, stream, retrieve, list and explicitly delete immutable binary attachments; full local replication, resumable transfer. | 7,34,45 |
| FR-11 | Stable Space/Document/Attachment references, basic metadata listing/filtering and subscriptions; application owns advanced queries and relationships. | 42–44 |
| FR-12 | DHT-first authenticated encrypted exchange via native Veilid services; direct content transport deferred. | 13,15,34 |
| FR-13 | Foreground automatic sync, best-effort background, pause/resume/manual retry; minimal persistent application outbox; native transport retries and lifecycle. | 16,37,47 |
| FR-14 | Converge authenticated Loro data and signed sequential administrative revisions; quarantine exceptional authority forks pending valid resolution. | 11,12,27 |
| FR-15 | Full replica of all live Space data on every eligible device; per-device persisted ACKs and status; missing data surfaced. | 7,24 |
| FR-16 | Revocation and rekey; transferable admin designation and ownership; root-authorized emergency takeover; no automatic survivor. | 10–12,27,29,30 |
| FR-17 | Reauthorize offline pending changes, preserve blocked work locally; 30-day horizon triggers rebuild, no automatic membership expiry. | 1,12,14 |
| FR-18 | Mandatory causal checkpointing and local pruning, shared deletion, tombstones and safe GC; retire obsolete DHT objects. | 14,18,45 |
| FR-19 | Use native Veilid maintenance and minimal application repair of live data, retire obsolete objects; backup archives separate. | 13,15,36 |
| FR-20 | Presence deferred; no initial presence protocol or correctness dependency. | 26 |
| FR-21 | Use Veilid default privacy routing; no separate Performance mode or deliberate silent downgrade. | 25 |
| FR-22 | Adaptive lossless compression and maximum-capacity fixed chunks; application receives original bytes. | 34,35 |
| FR-23 | Stable structured errors, state subscriptions, redacted local diagnostics; no built-in telemetry. | 24,39,43,47 |
| FR-24 | Compatible protocol evolution with explicit breaking upgrades and crypto agility; app owns app-schema compatibility. | 22,32,33,48 |
| FR-25 | Use Veilid default network participation and supported lifecycle/configuration; no mandatory app-operated server. | 37 |

## Permission matrix

| Operation | Owner: designated admin | Owner: other device | ReadWrite | Read |
|---|---|---|---|---|
| Read, replicate, ACK, repair verified content | Yes | Yes | Yes | Yes |
| Edit Space display name / app metadata, create/edit/delete content | Yes | Yes | Yes | No |
| Invite/admit/remove users, change roles, rotate shared keys, upgrade protocol | Yes | No | No | No |
| Transfer administration or ownership; delete Space | Yes | No | No | No |
| Link/revoke own devices (identity-level) | Only if identity admin | Only if identity admin | Only if identity admin | Only if identity admin |
| Leave own membership | After ownership transfer | After ownership transfer | Yes* | Yes* |
| Export local data/backup | Yes | Yes | Yes | Yes |

* A non-Owner may stop access locally and request authenticated removal; final membership revision and rekey use the designated admin. Emergency root-authorized takeover is a separate recovery path, not a normal role operation. The exact self-leave workflow and treatment of outstanding preauthorized invitations remain G2/G4. Repair never authorizes a new mutation. Read access cannot prevent copying already decrypted data.

## Non-functional requirements

| ID | Requirement | Evidence required |
|---|---|---|
| NFR-01 | No app-specific central account, database, mandatory relay or push dependency. | Two-device asynchronous live-network test; document public network bootstrap and browser transports. |
| NFR-02 | Application-layer E2EE for content and sensitive metadata; authenticated operations and key distribution; Veilid-native classical suite initially; future PQ migration. | Security design review, vectors, adversarial tests, independent audit before production. |
| NFR-03 | Local commits independent of network, crash recoverable within underlying durability constraints. | Fault injection before/after commit and ACK, native/browser restart tests. |
| NFR-04 | Rust native/browser WASM from foundation; feature-complete Flutter native/web first; Swift, Kotlin, TypeScript compatibility and smoke builds retained. | CI matrix, Flutter semantic suite, cross-SDK smoke; no untested parity claims. |
| NFR-05 | Bound untrusted parsing, decompression, memory, object sizes, retries, transfer concurrency, retained diagnostics. | Limit tests and mobile/WASM profiling; no unbounded allocation from network input. |
| NFR-06 | Valid content converges; accepted sequential authority converges; exceptional authority forks fail closed. | Property/permutation tests; Loro interoperability and security chain tests. |
| NFR-07 | No silent data loss or privacy/crypto downgrade; actionable degraded/error state. | Negative tests, explicit recovery copies and upgrade gates. |
| NFR-08 | Portable versioned protocol, deterministic CBOR, public conformance fixtures, permissive distribution intent. | Independent decoder fixtures, CI license inventory, reproducible releases. |
| NFR-09 | Battery, metered network and storage awareness; no mandatory background execution. | Resource policy tests on real phones and browsers, published measurements. |
| NFR-10 | No plaintext content, private keys or recovery secrets in logs; no automatic external reporting. | Diagnostic leak tests and network inspection. |

## Proposed limits (ADR-008)

| Resource | Default | Protocol ceiling (provisional) |
|---|---:|---:|
| Attachment original bytes | 5 MiB | **5 MiB (approved hard ceiling)** |
| Loro document | 2 MiB | 10 MiB |
| Live logical Space content | 50 MiB | 250 MiB |
| Active members | 20 | 100 |
| Active devices per Space | 50 | 250 |

Define precise logical versus stored size, compression accounting, history overhead, concurrent admission/size-limit conflicts and local quota behavior before enforcing wire limits. Configured soft limits must not cause replicas to disagree on the validity of already accepted operations. Proposed behavior: locally refuse new growth beyond known limits, retain remote accepted operations or surface an explicit blocked/incomplete state; never truncate valid data. Hard limits apply to safely decoded inputs. Space size must not be confused with DHT record size. No performance numbers are yet validated; benchmark rather than invent throughput or battery SLAs.

## Out of scope

Custom CRDTs, custom public network, mandatory central services, multi-identity simultaneous operation, additional on-device encryption layer, per-field/document ACLs, selective replication, distributed cross-document transactions, semantic relationship engine, general query engine, persistent notification history, application schema governance, external telemetry, permanent network storage or cryptographic erasure of data already disclosed. No automatic network recovery directory, backup encryption, initial PQ suite, direct-content protocol, presence, or custom network resource scheduler. No production claim until review and validation.

## v0.3.1 acceptance requirements

FR-09/13 and NFR-03/07 incorporate the commit, ownership and pending-work rules in [ADR-052](03-decisions.md#adr-052--local-replica-and-platform-qualification). FR-23 requires callers to distinguish writer contention, storage failure, a size limit and publication blocked by authorization. NFR-04/08 require separate platform evidence and locked dependency-update checks. Under ADR-008, the notes example’s 256 KiB UTF-8 input cap and 2 MiB snapshot cap are local admission limits. They do not establish wire limits.
