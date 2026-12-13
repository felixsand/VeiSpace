# VeiSpace — Conformance scenario backlog

Status: test specifications, not executed tests. Fixtures shall record inputs, causal graph, delivery permutations, exact expected state and error code after relevant gates freeze. Use virtual clock for 30-day tests and separate live-network smoke. A = Owner, B = ReadWrite, C = Read unless stated; devices A1/A2 etc. Use synthetic keys and data only.

| Test | Setup and stimulus | Expected result | Gate / invariant |
|---|---|---|---|
| C01 | Encode same numeric-field map on native and WASM; reorder source fields | Identical canonical bytes; reject noncanonical signed form | G1/G6, 07 |
| C02 | Duplicate keys, non-shortest ints, deep maps, unknown critical field | Bounded reject; unknown optional handled without signature change | G1/G6, 07 |
| C03 | Tamper required native signature, suite ID or AAD; attempt incompatible suite | Reject; no silent downgrade; classical suite explicitly identified | G1, 02/07 |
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
| C14 | Owner’s A2 is authorized but only A1 is admin; A2 attempts admission/rekey | Reject admin mutation; A2 may edit/replicate content | G2, 02/06 |
| C15 | Admin revision chain received out of order or replayed; invalid predecessor | Pending until valid predecessor; replay idempotent; invalid revision rejected | G2, 01/02 |
| C16 | A1 transfers admin to A2; old A1 attempts revision after transfer | A2 alone administers after accepted transfer; A1 still has content rights if not revoked | G2/G4, 02/06 |
| C17 | Sole Owner attempts leave/downgrade without effective transfer | Reject; valid transfer or authenticated Space deletion allowed | G2, 06 |
| C18 | B's already-published edit concurrent with removal, dependent snapshots | Exact frozen causal policy; all replicas same outcome; preserve recovery as required | G2, 01/02 |
| C19 | Cloned admin signs conflicting successors; different epoch keys | Detect fork, quarantine dependent admin effects/key release and affected publication; explicit recovery; local edits retained | G2, 01/03 |
| C20 | Identity admin A1 links A2/A3; A2 attempts to link A4 or revoke A3 | Reject ordinary device administration; A1 may explicitly revoke A2 while A3 remains approved | G2/G4, 02/03 |
| C21 | Transfer identity administration A1 to A2; old A1 attempts revision | Only A2 can administer after validated transfer; forks quarantined, no automatic dual authority | G2, 02 |
| C22 | Root phrase after all devices lost, no archive or available linked device | Fresh identity authority/reset; no guaranteed Space discovery, keys or content; explicit identity-only status | G2/G4, 14 |
| C23 | Writer churn, original writers unavailable; fresh device starts with locators from archive or invite | Discover available valid records, report stale/unknown freshness; no phrase-only locator requirement | G3, 12/14 |
| C24 | Stale valid backup after user removed from Space | Restore local prior data as available, no restored membership authority or new key | G2/G4, 03 |
| C25 | Corrupt archive, traversal, symlink, oversize entry or interruption during restore | Reject/stage safely without replacing active state; no password/KDF or implied archive authenticity | G4/G5, 04 |
| C26 | Targeted invite accepted by intended identity with designated admin offline, records available | Accepted via defined preauthorization/key flow; wrong identity/replay rejected | G4, 02 |
| C27 | Generic link accepted without designated admin approval; expired/revoked link | Pending or rejected; no Space key or membership without approved policy | G4, 02 |
| C28 | Delete document concurrently with edit; compact then receive stale edit | Tombstone wins; no resurrection or ID reuse | G2/G5, 05 |
| C29 | Device 31 days offline with unsent work; shallow checkpoint available | Preserve copy, rebuild, no blind import across pruned dependencies | G5, 04/05 |
| C30 | Eligible device lacks ACK; checkpoint/GC attempted | Retain needed history; no false full replication | G5, 10/12 |
| C31 | Delete an object while its whole-object reuse remains referenced; crash mid-GC | Retain needed object; reclaim unreferenced bytes safely after restart | G5, 10 |
| C32 | Received object partially staged; crash before local import | No ACK; resume verified transfer; no partial visible data | G5, 08 |
| C33 | Protocol unknown major/critical feature, old suite downgrade attempt | Explicit incompatibility, local state retained, no unsafe write | G6, 07 |
| C34 | Different apps same profile, unknown app schema; authorized device links | Replicate opaque valid app data; app handles migration; no implicit credentials | 11 |
| C35 | Cross-Space reference to unauthorized/deleted target | No access grant; safe inaccessible/deleted result | 02/11 |
| C36 | Subscribe concurrently with committed edit and event coalescing | Initial state + revision, no undetectable missed state, reload on overflow | 04 |
| C37 | Network errors and restart; permanent invalid signature | Persistent backoff for temporary; no endless malicious retry | 02/04 |
| C38 | Default private/safety route unavailable | Explicit blocked/degraded state; no deliberate weaker fallback | 15 |
| C39 | Inject secret sentinel in content/name/phrase/invite; inspect logs and DHT outer data | No forbidden plaintext/secrets; sanitized export | 13 |
| C40 | Flutter native + Flutter Web + Rust share notes profile; TS/Swift/Kotlin smoke/interoperate when available | Feature-complete Flutter semantics; protocol convergence; no untested SDK parity claim | G0/G6, 01/11 |
| C41 | Browser quota eviction / storage unavailable | Explicit recovery/degraded state, no false durable commit claim | G5, 04 |
| C42 | Concurrent growth across configured local limits | No silent truncation or divergence; exact deterministic policy | G5, 01/04 |
| C43 | ACK for stale frontier or revoked/unknown device | Not counted toward current full replica coverage | G2/G5, 12 |
| C44 | Veilid watch missed; native rehydration or deferred queue used | Recover through verified pull/repair; queued does not mean published, no duplicate logical edit | G3, 04/12 |
| C45 | Restore stale archive with revoked identity epoch or tampered authority proof | Reject invalid authority; no automatic permission grant; explicit freshness unknown | G2/G3/G4, 03/14 |
| C46 | Lose A1; A recovers with root phrase and available Space locator/proof from archive or surviving authorized device | New validated admin generation, old authority rejected after learned takeover; fresh credentials and rekey | G2/G3/G4, 06/14 |
| C47 | Transfer ownership A to B; A later attempts root takeover | No restoration of former ownership; validate transfer continuity | G2/G4, 02/06 |
| C48 | Concurrent recovery/transfer or two root takeovers | Detect unresolved fork; quarantine dependent grants/key releases; no automatic winner; preserve local work | G2, 02/06 |
| C49 | Ordinary member revokes device while admin offline | Revocation recognized; affected epoch publication pending rekey, local commits continue; exclude revoked recipient when admin returns | G2, 03/04 |
| C50 | Attachment sizes 5,242,880 and 5,242,881 original bytes, including compressed input | At ceiling accepted if other limits permit; over ceiling rejected, no truncation | G5/G6, 09 |
| C51 | Safe checkpoint with obsolete local history and DHT objects | Actual logical local reclamation measured; obsolete objects no longer repaired; live data and authority evidence retained | G5, 05/10 |
| C52 | Forged actor attribution or snapshot containing unverified operations | Reject/quarantine according to frozen provenance rule; no authoritative import merely because snapshot signed | G2/G5, 02 |
| C53 | All Veilid records lost; unencrypted archive stored outside network | Restore available local content; phrase needed for root authority; no guaranteed current membership or external storage integration | G3/G4, 12/14 |
| C54 | Identity admin lost; root phrase resets registry while old device offline | Fresh designated admin, prior devices rejected after learned reset; re-link explicitly; Space admin takeover separate | G2/G4, 02/14 |
| C55 | Export archive with content and keys; inspect actual bytes | Unencrypted standard archive; warning shown; no root seed or reusable device/transport private key; no automatic network upload | G4, 13/14 |
| C56 | Deferred DHT write queued then relevant revocation learned before delivery | Prevent stale sensitive submission where supported; otherwise online-only/gated path; preserve unsent edits; no false publication claim | G2/G3, 03/04/12 |
| C57 | Native DHT transaction fails or partitions during admin publication | No inferred global authority finality; signed chain remains authoritative; explicit pending/failure, idempotent retry | G2/G3, 02/04 |
| C58 | Generated Flutter native/web binding calls same core and archive restore | Matching tested semantics, no separate crypto or synchronization logic | G0/G4/G6, 11/14 |

## Fixture format proposal

Each test case includes `id`, `protocol_major`, `suite`, `object_format`, `seed`, `input_files`, `steps`, `delivery_order`, `expected_state`, `expected_error`, `invariants`, `gate` and fixture hash. Keep binary `.cbor`, `.bin` and expected JSON diagnostic forms; test-only deterministic randomness must never be selectable in production. Freeze exact serialization and cryptographic fixtures only after reviewed constructions and deterministic rules exist.

### Milestone 1 evidence

C07 has partial executable coverage in the Rust core process-restart test.
It verifies rollback and abrupt exit after an acknowledged commit, including
the pending token. C40/C58 have generated bridge smoke coverage and a browser
notes restart exercise in `ci/test-web.sh`. Archive, authorization, convergence
and eviction scenarios in those rows remain open. See
[the platform evidence matrix](../docs/12-foundation.md#executed-verification).

## v0.3.1 acceptance scenarios

These are acceptance specifications. The [milestone report](../docs/12-foundation.md#executed-verification) records executed coverage.

| ID | Exercise | Required result |
|---|---|---|
| C59 | Start from a known committed pair. Interrupt before commit, abort a staged write, inject a backend error, restart after acknowledgement, and test power loss separately. | Rejection preserves the old pair. An interrupted, unacknowledged call recovers one complete pair. Acknowledged success restores the new pair within the qualified backend durability conditions. Record each failure mode separately. |
| C60 | Race two writable opens on one namespace using separate SDK instances, native processes and browser tabs. Terminate the winning owner while editing, then reopen. | Exactly one writer can mutate. The competitor receives focus, read-only access or busy. Reopening recovers a consistent pair and permits a new writer. |
| C61 | Qualify a target on its normal backend and repeat after a dependency update. | Record the four ADR-052 outcomes, exact versions and configuration. Regenerate bindings and run both native and browser restart tests on the candidate lockfiles. |
| C62 | Append two distinguishable edits offline to one document. Exercise the proposed coalescing path, terminate, reopen, then deliver valid revocation evidence before publication. | Both edits remain recoverable locally. No affected content is submitted for publication. The application receives a blocked state with an authorization reason. Repeat without coalescing as a control. |
| C63 | Hold final visible text constant while growing history through repeated edits. Measure logical bytes, exported snapshot bytes and history independently. Attempt an edit over the snapshot budget and repeat with exhausted backend quota. | Report the applicable failure, preserve the prior readable document and pending intent, and record the measurement method. No silent truncation. |

C60 is implemented for the notes namespace in the Linux process-restart test
and Chromium two-tab editor test. See the [writer ownership implementation record](../docs/12-foundation.md#follow-up-implementation--local-writer-ownership-adr-052--c60).

C59 and C63 implementation coverage is mapped in the [local usage and
save failure qualification record](../docs/12-foundation.md#local-usage-and-save-failure-qualification-c59-and-c63).

C62 local recovery is covered by the abrupt native restart test with two
distinct offline edits and the legacy marker upgrade test. Authenticated
revocation and publication behavior remain separate checks under G2.

The G1 identity-revocation fixture exercises exact CBOR bytes,
field-by-field signature binding, signing key replacement and rejection of
noncanonical input with a valid signature. It covers part of C01–C03.
Linux and Chromium execute the same fixture source and check the same
Linux-generated public verification vector. Production wire vectors and
signed authority admission remain open.

The controlled C62 scenario validates Veilid-signed revocation against the
fixture checkpoint after reopening the note. It verifies the structured
revocation reason, exact preservation of pending data, and zero recorded
submissions for combined and separate batches. Replay is idempotent. A
conflicting signed successor persists a fork and blocks both batches after
restart. A two-revision successor chain is accepted, a later revision with a
missing predecessor is not admitted, and descendants after a known fork are
rejected. The fixture bounds its stored chain at 32 revisions. This is
controlled sender coverage, with shared authority bootstrap and real transport
qualification still open.

### P3.2A recovery candidate (G1, ADR-030)

- Synthetic entropy 00..1f: exact HKDF outputs in the identity proposal;
  repeat input yields same output, changed entropy and purpose differ.
  Implemented fixture; native/browser execution pending.
- Mnemonic roundtrip, invalid checksum, unknown words, wrong word count,
  normalization and bounds: planned, not implemented.
- Recovered VLD0 public descriptor parity, independent fresh device keys,
  no root retention across restart: planned, not implemented.


### P3.2B.2a candidate platform entropy

- Fresh platform entropy produces a valid 24-word phrase and recovers the
  same entropy and HKDF output. Independent sample differs. Implemented,
  native/browser execution pending. Entropy failure injection and VLD0
  root identity conformance remain planned.

### Batch 02 candidate identity fixtures (not executed)

- Same valid recovery phrase reconstructs the same VLD0 public key; changed
  entropy yields a different key; invalid phrase rejected.
- Veilid validates reconstructed keys and root/device proof domains;
  substituted device and incorrect verifier rejected.
- Device secret ProtectedStore readback validates against its public key;
  mismatched key rejected; fixture slot removed. No root secret stored.
- Missing credential or secret and failed verification block activation in
  the state model. Real interrupted writes and restart recovery remain future
  integration tests. Native fixture disk and browser localStorage are not
  evidence of secure keychain persistence.

Batch 03 candidate cases: orderly reopen with secret-only interruption,
verified public credential activation, substituted proof and missing secret;
registry unauthorized issuer, sequence gap/replay, targeted revocation,
revoked-device reuse rejection and explicit admin transfer. Actual process
crash and authenticated registry transitions remain planned, not executed.

### Batch 04 candidate Space policy

Test designated admin versus other Owner devices, ReadWrite versus Read,
explicit same-Owner admin transfer, stale sequence rejection, member removal,
known device revocation, rekey blocking, fork blocking and no automatic admin
successor. These are semantic fixtures, not signed-chain or durable document
integration evidence. Pending: authenticated scoped revisions, successor proof,
root reset, ownership transfer, actual epoch rotation and persistent outbox.

### Batch 05 candidate (pending execution)

`signed_transfer_and_encrypted_epoch_candidates`: verify distinct transfer and
successor domains, wrong signer/scope/sequence rejection, AEAD roundtrip,
wrong epoch key/context and tampered ciphertext rejection, separate ephemeral
DH keypairs and recipient/context-bound synthetic envelope. Native and WASM.
Still required: authenticated predecessor chain and fork integration, root recovery,
real epoch serialization and recipient authorization, durable publication and nonce
lifecycle, independently reviewed vectors and bounded decoding (G1/G2).

Batch 06 candidate (pending execution): extend `crypto_candidate::signed_transfer_and_encrypted_epoch_candidates` with actual replacement epoch wrapping, issuer signature, durable pending revision read, single-chunk encryption and manifest signature, wrong epoch and tampered manifest/chunk checks, competing signed evidence and retained pending work. This is a local fixture, not a production protocol or executed conformance result.

Batch 07 candidate (not yet executed): `publication_candidate::encrypted_outbox_restart_and_authority_gate` exercises current-head signed transfer, invalid acceptance and replay rejection, former administrator rejection, three encrypted chunks, wrong epoch key, orderly TableStore reopen, reordered chunk rejection, explicit blocked gate and retained local pending revisions. Authority and key remain in memory; no crash or full replication claim.

Batch 08 extends the existing publication restart case with persisted signed
transfer replay, ProtectedStore epoch recovery, incomplete state rejection,
invalid acceptance and missing key rejection. Orderly restart only; no
production security or atomic cross-store claim. Expected counts unchanged.

Batch 09 candidate (qualification pending): missing activation commitment and
mixed authority/epoch generation reject encrypted outbox recovery; pending
local revisions remain intact. Consistent-generation rollback is not covered.

Batch 10 candidate (not executed): extend publication restart test with staged
replacement epoch, separate protected slots, explicit activation pointer,
caller-supplied minimum generation, old signer rejection, wrong key rejection,
orderly restart and missing replacement secret. Registry-backed revocation,
rollback-resistant high-water mark and actual crash recovery remain pending.

Batch 11 candidate (pending execution): signed registry link/revoke, wrong
signer and replay rejection, stale registry head publication denial, replacement
key rejection of old ciphertext, revoked Space administrator denial and retained
pending revision. Test-only; not G1/G2 exit evidence.

Batch 12 candidate extension (qualification pending): persist signed registry
history, reopen and replay against trusted genesis; reject reordered history and
wrong genesis; revoked administrator remains blocked and pending edits recover.
ADR-053/G2/G5. Abrupt termination, fork evidence, atomic activation and rollback
remain unexecuted scenarios.

### Transport regression coverage (ADR-049, controlled only)

- captured_bootstrap_records_match_pinned_keys verifies both captured signatures and rejects a changed TCP port on each.
- tcp_preflight_distinguishes_closed_and_open_ports checks the native Veilid connector on loopback. No bootstrap protocol or remote peer is inferred.
- offline_snapshot_exchange_and_revoked_retry requires a reopened local DHT record to retain the exact encrypted bytes and report the offline subkey before controlled import. An offline write cannot satisfy the live test.
- veilid_live_delivery is separately opt-in. Failure to resolve, connect, reach public routing or retrieve the same bytes from an independent engine must fail qualification.
