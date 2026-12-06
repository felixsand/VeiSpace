# VeiSpace — Conformance scenario backlog

Status: test specifications, not executed tests. Fixtures shall record inputs, causal graph, delivery permutations, exact expected state and error code after relevant gates freeze. Use virtual clock for 30-day tests and separate live-network smoke. A = Owner, B = ReadWrite, C = Read unless stated; devices A1/A2 etc. Use synthetic keys and data only.

| Test | Setup and stimulus | Expected result | Gate / invariant |
|---|---|---|---|
| C01 | Encode same numeric-field map on native and WASM; reorder source fields | Identical canonical bytes; reject noncanonical signed form | G1/G6, 07 |
| C02 | Duplicate keys, non-shortest ints, deep maps, unknown critical field | Bounded reject; unknown optional handled without signature change | G1/G6, 07 |
| C03 | Remove one required hybrid signature; tamper suite ID or AAD | Reject; no classical fallback | G1, 02/07 |
| C04 | Swap chunk index/object context, truncate/tamper chunk or manifest | Integrity failure; not imported or ACKed | G1, 08/09 |
| C05 | Encode object exactly at subkey limit and one byte over; pack record near total limit | Valid fits; over-limit refused or split; exact bounds | G3/G6, 09 |
| C06 | Zstd compressible text, incompressible image, crafted decompression bomb | Exact roundtrip; bypass nonbeneficial; bounded rejection | G1/G5, 09 |
| C07 | A1 offline local edit; crash before/after durable commit | Before: no successful commit; after: state/outbox restored | G5, 04 |
| C08 | A1 and B1 edit same Loro doc independently; duplicate/reorder updates | Same valid content after exchange; idempotent imports | 01 |
| C09 | A1 publishes DHT, goes offline, B1 later fetches without overlap | Verified available content converges; direct not required | G3, 09 |
| C10 | Delete/evict one DHT chunk; another authorized Read replica repairs under its own writer key | Same immutable bytes recovered; no content author privilege | G3, 09 |
| C11 | All available replicas gone, missing checkpoint | Explicit incomplete/degraded; no fabricated data or ACK | G3/G5, 12 |
| C12 | C1 tries edit, metadata mutation, delete and invite via each SDK | Permission denied; read/repair/ACK allowed | G2, 02/11 |
| C13 | Owner removes B while B edits offline; B learns removal before upload | Block publication, retain local recovery copy, no new key | G2, 03/04 |
| C14 | Two Owners concurrently change B to different roles | Least permission for concurrent role change; all permutations same | G2, 01 |
| C15 | Concurrent remove vs grant for B | Remove wins under defined causality; later valid grant only if authorized | G2, 01/02 |
| C16 | A and another Owner concurrently remove each other | Deterministic eligible surviving Owner per frozen rule; rekey | G2, 01/06 |
| C17 | Only Owner attempts leave/downgrade; concurrent Space deletion | Local guard; final deleted Space or valid Owner per G2 precedence | G2, 06 |
| C18 | B's already-published edit concurrent with removal, dependent snapshots | Exact frozen causal policy; all replicas same outcome; preserve recovery as required | G2, 01/02 |
| C19 | Two valid concurrent epoch transitions with different keys | Reconcile security DAG; new resolved epoch; no known revoked recipient | G2, 01/03 |
| C20 | A1 links A2; A2 links A3; revoke A2 DeviceOnly vs Cascade | DeviceOnly retains causally prior A3; Cascade revokes exclusive dependent A3 | G2/G4, 02/03 |
| C21 | A2 delegates A3 concurrently with A2 revocation | Revocation wins; A3 not authorized through that delegation | G2, 02 |
| C22 | Root phrase reset after all original devices lost | Fresh auth epoch/device, prior devices rejected once known, valid memberships restored only if records available | G2/G3/G4, 14 |
| C23 | Churn through device writer records, original writers unavailable; fresh phrase-only device starts with stable root locator | Locate valid available current records per G3; stale/unknown freshness explicit | G3, 12/14 |
| C24 | Stale valid backup after user removed from Space | Restore local prior data as available, no restored membership authority or new key | G2/G4, 03 |
| C25 | Wrong backup password, tampered header, interruption during restore | Fail without replacing active state; bounded KDF; staged recovery | G1/G4, 04 |
| C26 | Targeted invite accepted by intended identity with Owner offline, records available | Accepted via defined preauthorization/key flow; wrong identity/replay rejected | G4, 02 |
| C27 | Generic link accepted without Owner approval; expired/revoked link | Pending or rejected; no Space key or membership without approved policy | G4, 02 |
| C28 | Delete document concurrently with edit; compact then receive stale edit | Tombstone wins; no resurrection or ID reuse | G2/G5, 05 |
| C29 | Device 31 days offline with unsent work; shallow checkpoint available | Preserve copy, rebuild, no blind import across pruned dependencies | G5, 04/05 |
| C30 | Eligible device lacks ACK; checkpoint/GC attempted | Retain needed history; no false full replication | G5, 10/12 |
| C31 | Two retained objects reference same chunk; delete one then crash mid-GC | Chunk remains until all required refs gone; restart safe | G5, 10 |
| C32 | Received object partially staged; crash before local import | No ACK; resume verified transfer; no partial visible data | G5, 08 |
| C33 | Protocol unknown major/critical feature, old suite downgrade attempt | Explicit incompatibility, local state retained, no unsafe write | G6, 07 |
| C34 | Different apps same profile, unknown app schema; authorized device links | Replicate opaque valid app data; app handles migration; no implicit credentials | 11 |
| C35 | Cross-Space reference to unauthorized/deleted target | No access grant; safe inaccessible/deleted result | 02/11 |
| C36 | Subscribe concurrently with committed edit and event coalescing | Initial state + revision, no undetectable missed state, reload on overflow | 04 |
| C37 | Network errors and restart; permanent invalid signature | Persistent backoff for temporary; no endless malicious retry | 02/04 |
| C38 | Private route unavailable while Performance permitted by implementation | Private mode blocked; no silent fallback | 15 |
| C39 | Inject secret sentinel in content/name/phrase/invite; inspect logs and DHT outer data | No forbidden plaintext/secrets; sanitized export | 13 |
| C40 | Flutter native + Flutter Web + TS + Rust share notes profile, then Swift/Kotlin join | Equivalent API semantics and valid object/Loro convergence | G0/G6, 01/11 |
| C41 | Browser quota eviction / storage unavailable | Explicit recovery/degraded state, no false durable commit claim | G5, 04 |
| C42 | Concurrent growth across configured local limits | No silent truncation or divergence; exact deterministic policy | G5, 01/04 |
| C43 | ACK for stale frontier or revoked/unknown device | Not counted toward current full replica coverage | G2/G5, 12 |
| C44 | Presence disabled then enabled, expired event, unauthorized sender | No default history; expired/invalid event ignored; no effect on correctness | 02 |
| C45 | Recovery record signed by revoked device or stale auth epoch | Reject known stale authority; unknown freshness explicitly indicated | G2/G3/G4, 03/14 |

## Fixture format proposal

Each test case includes `id`, `protocol_major`, `suite`, `object_format`, `seed`, `input_files`, `steps`, `delivery_order`, `expected_state`, `expected_error`, `invariants`, `gate` and fixture hash. Keep binary `.cbor`, `.bin` and expected JSON diagnostic forms; test-only deterministic randomness must never be selectable in production. Freeze exact serialization and cryptographic fixtures only after reviewed constructions and deterministic rules exist.
