# VeiSpace — Security specification draft

**Status:** architecture-approved security objectives; proposed construction, not audited. This is not a cryptographic protocol ready for deployment. G1-G4 in the open-issues register are mandatory before affected protected-network features ship.

## 1. Assets and adversaries

Protect network content, attachments, names and app metadata, Space membership and contacts where practical, root/device private keys and epoch keys. Portable backup archive confidentiality is outside VeiSpace and belongs to user-selected storage. Maintain authenticity, integrity, local availability, causal authorization and controlled future disclosure. Availability is best effort across the public network.

| Threat | Required mitigation | Residual risk |
|---|---|---|
| Passive network observer / untrusted DHT node | App-layer E2EE; opaque locators, minimal metadata; Veilid default privacy routing | Traffic timing, size, transport correlation and availability visible in some cases |
| Malicious network node / peer | Strict bounded decoding, signatures, AEAD, hash verification, dependency and role validation | Dropped or withheld data, partitions and denial of service |
| Stale or malicious authorized writer | Causal auth proofs, role check, revocation, rekey, signed immutable history, deterministic conflict rules | Can make valid destructive edits within role; can copy readable data |
| Compromised device | Explicit revocation, new device credentials and epoch keys, root reset if necessary | Content/keys already known remain compromised; partitions delay enforcement |
| Stolen root phrase | No routine root retention or archive export; user warning and incident handling | Root authority compromised; migration may require re-verification |
| Exposed unencrypted backup archive | Explicit sensitivity warning; user-selected protected destination; exclude reusable private identity/device credentials | Content and exported Space keys exposed; no backup confidentiality guarantee |
| Replay, rollback, equivocation | Signed causal links, known high-water marks, replay IDs, checkpoint validation, compare available replicas | Fresh recovering device cannot prove globally latest absent trusted fresh source |
| Malformed data / resource abuse | Strict size/depth/rate/CPU limits, decompression bounds, sandboxed staged validation | Resource exhaustion and censorship remain possible |
| Local browser/OS/host app compromise | Platform key protection, TableStore, no secret logging, app trust disclosure | No extra at-rest layer; same-origin scripts or unlocked device may access plaintext |
| Quantum-capable adversary | Versioned suite for future Veilid PQ migration | Initial classical encryption/signatures are not PQ; harvest-now-decrypt-later risk accepted |

Non-goals: anonymous membership against other authorized members, Byzantine consensus, instant revocation, prevention of authorized data copying, coercion resistance, perfect forward secrecy for stored history, permanent erasure, protection from a malicious host application explicitly approved as a device, globally complete discovery under adversarial network suppression.

## 2. Cryptographic policy

Use Veilid's supported cryptographic services (ADR-009), not a parallel cryptographic stack. Candidate initial profile is VLD0 or the supported classical system at the pinned release: use native signature/verification, secure randomness, key agreement/key encapsulation if suitable, authenticated encryption and hashing. Do not assume APIs or algorithms merely from feature names. G0/G1 must confirm exact functions, key types, byte formats, authenticated context, native/WASM parity, nonce strategy and review whether Veilid provides a suitable key envelope and domain-separated KDF. If missing, raise a design gate; no ad hoc DH, encryption or KDF construction. Use a fixed versioned VeiSpace suite identifier, not implicit transport negotiation. Distinct transport, identity, device, Space and object keys; native Veilid crypto protects application payloads before DHT publication and does not replace signed application authorization. Bind protocol/suite/domain/identity/Space/epoch/message context to signatures and AEAD; never reuse nonce/key pairs. Preserve exact bytes across retries. Require vetted entropy and known-answer/negative tests. No PQ protection promised initially; future Veilid-supported PQ migration needs explicit review, authenticated suite transition, identity continuity and rekey. Previously captured classical ciphertext is not retroactively protected.

## 3. Identity and device authority

Root identity is reconstructed from a 256-bit recovery seed represented by 24 words (candidate BIP39; exact derivation G1). Root public identity is stable within the supported suite; root private material is transient on creation/recovery and never part of everyday storage, Private User Space or standard backup. Protect device secrets with Veilid ProtectedStore where available and TableStore platform protections; do not add a separate at-rest encryption layer. Separate transport writer and application device keys; use fresh keys/actor IDs on recovery. Do not log keys, phrases or exported archive contents.

One designated identity administration device signs sequential device registry revisions: generation, sequence, predecessor, user, designated issuer and operation. Genesis/root reset is root-authorized. New devices may initiate link requests, but only current identity admin approves after authenticated possession/pairing proof; they inherit content access, not identity or Space administration. Planned identity admin transfer to another approved device is signed with successor acceptance and fresh authority boundary. Revoke a specified device; no delegation descendants or cascade mode. Other independently authorized devices remain authorized. If identity admin is lost, the root phrase enables fresh-device reset and new registry generation, invalidating prior device authorizations after reconciliation. Explicitly re-link other devices. Concurrent resets, clone/equivocation and transfer races remain G2; quarantine unresolved authority, never grant both branches or assume clock ordering. Content editing stays offline-first.

Private User Space contains profile, contacts, membership refs, necessary key material and verified registry proofs; not authority by virtue of CRDT membership. Root recovery alone restores identity, not discovery or data. A surviving authorized device or user archive provides membership refs, keys and content. Known revoked devices cannot receive new keys. Rotate affected private keys through identity admin and shared Space keys through each designated Space admin; block new publication under known compromised epochs pending rekey, preserve local edits. No root reset automatically grants Space administration; follow ADR-027 for owned Spaces.

## 4. Membership security model

### 4.1 Authority boundary

Exactly one Owner user and one designated administrative device per active Space. Other Owner devices have ReadWrite content access but cannot sign administrative revisions. The user-device registry is a separate sequential authority chain; it never grants Space admin implicitly. Space genesis binds immutable Space ID/profile, Owner root identity and initial administrative device proof. The admin signs sequential revisions; Loro contains application data only.

Each revision must bind Space ID, authority generation, monotonic sequence, previous revision hash, operation and issuer identity/proof. Validate canonical encoding, signature, predecessor, current designated device and user authorization, recipient proofs and lifecycle before effects. Duplicate revisions are idempotent. Missing predecessors are pending within resource limits; contradictory signed successors are exceptional forks, not independent changes to merge. Transport writer privileges are not administrative privileges. No last-writer-wins, rollback-both, or deterministic surviving Owner.

### 4.2 Transfer and recovery

- Planned device transfer: current admin signs transfer to an already authorized replacement device of the same Owner. Replacement proves possession of its own credentials; the former device ceases admin authority at the transfer boundary. Do not copy admin signing keys. Ordinary transfer requires the current admin to be available, not continuously online afterward.
- Ownership transfer: current admin authorizes a specific successor user and designated device, with successor acceptance and proof of possession; existing Owner becomes non-Owner under the explicit transfer policy. Do not create two Owners or remove the sole Owner without an effective successor. Exact acceptance, former Owner content role and atomicity are G2/G4.
- Emergency takeover: current Owner reconstructs root authority temporarily from the recovery phrase/keys and authorizes a fresh replacement device and new administrative generation. Root proof binds the Space and referenced authority. Superseded admin cannot issue accepted new revisions after valid takeover is learned. If root recovery resets identity devices, apply ADR-030 and affected key rotations. The phrase does not establish that the user still owns the Space; a valid ownership transfer must not be reversed by a former Owner’s root proof. Root secret is never permanently installed on everyday devices.
- If admin is offline or lost, all eligible devices can continue local edits and normal synchronization under accepted unaffected epochs; membership/admin operations wait for transfer/recovery. Known revocation that requires rekey blocks affected new publication until a valid new key is issued, but local commits remain possible.

### 4.3 Exceptional forks and bounded guarantees

Single-writer authority removes routine competing membership operations, not Byzantine equivocation, stale restoration, simultaneous root takeovers or transfer/recovery races. G2 must define a validated transition state machine, proof of authority continuity, fork detection, canonical handling of conflicting generations, and recoverability without relying on clocks or first arrival. Proposed interim fail-closed behavior: quarantine conflicting revisions and any dependent grants, key releases and publication; surface administrative conflict, preserve committed work and require a validated recovery path. Do not automatically choose a branch or restore old Owner authority. Fresh clients can see stale valid prefixes; known high-water marks and cross-checks help but do not prove global freshness. No central sequencer or consensus service is introduced.

Content admission still needs a causal policy for writes concurrent with revocation and dependent operations. Preserve local unauthorized work, reject known-invalid future writes, validate authenticated actor binding and snapshot provenance before import. Previously disclosed plaintext/keys cannot be withdrawn. A signature on a snapshot does not independently prove every embedded operation authorized; G2/G5 must specify validation or explicit checkpoint trust and rebuild rules. Test delivery permutations, admin loss, stale proof, fork, transfer and recovery. No claims of instantaneous global revocation.

## 5. Space key hierarchy and rotation

Each Space epoch has fresh 256-bit secret generated by an eligible device, with domain-separated child keys for object/document/metadata and key-envelope uses. Derive only with reviewed context and nonce rules. Shared epoch transition is issued by the designated administrator and bound to an accepted security revision and identity device frontier. Recipient-specific key envelopes use reviewed Veilid-native public-key key-envelope mechanism to authorized device encryption keys; recipient identity and Space/epoch bound to context. Use separate Private User Space epochs. Do not publish key packages visible in plaintext or use old shared key to transport a new epoch key after removal. On join, rotate and share necessary old keys for currently live data; do not intentionally distribute deleted content. Existing historical ciphertext need not be rewritten. Key retention must support all current live objects; pruning historical keys only after reference and recovery analysis.

| Event | Policy |
|---|---|
| New user admitted | Rotate Space epoch; share required current-content keys |
| User removed | Rotate; exclude removed user/devices from new key envelopes |
| Device revoked / root reset | Rotate affected private/shared Spaces; authenticated coordination required |
| New trusted device | No routine Space rotation; provision existing authorized keys |
| ReadWrite -> Read, or former Owner retains read access after transfer | No mandatory rotation; enforce write authority independently |
| Manual/compromise rotation | Rotate with authenticated issuer and resolved recipient set |
| Conflicting epochs / authority fork | Quarantine dependent publication and key releases pending validated authority recovery; no arbitrary last-writer-wins |

Key possession is not write permission; Read users can decrypt and repair but cannot sign authorized edits. Where revocation targets an ordinary member’s device, approved policy still requires rekey; the designated administrator issues the shared epoch revision, and the request and pending behavior must be specified. After known revocation, no new content under a key known to be available to removed device; pending operations wait for resolved epoch. Partitioned devices may still use old keys until they learn removal; report this limit. No forward secrecy guarantee for historical ciphertext accessible via stored/recovery keys.

## 6. Invitations and recovery

Contact card identifies the root public identity and authenticated contact/discovery descriptor. Targeted invite is authenticated preauthorization limited to recipient, Space, scope, role, unique invitation ID and optional expiration/revocation. Generic link is a request capability, not membership; Space admin approves. No direct Space epoch secret in link; never log tokens. Join proof establishes recipient device/user binding; prevent replay and privilege escalation. G4 must specify asynchronous key provisioning and cancellation semantics; if necessary records/keys unavailable, show pending. Identity linking separately requires identity admin and authenticated possession proof.

No automatically maintained recovery records and no stable phrase-derived recovery DHT locator. A recovery phrase reconstructs root authority; restore private state, membership refs, current content and required epoch keys from a surviving eligible device or explicit portable archive. Verify available signed history, known high-water marks and current ownership before issuing network changes. Old data in an archive is not current authority. When all devices are lost and no archive is available, identity-only recovery may be possible, not Space rediscovery or data recovery. Root reset uses fresh device and writer credentials; do not clone prior devices.

### Portable backup archive (intentionally unencrypted)

Prefer a standard streaming TAR container using an existing maintained library (`tar` candidate); VeiSpace defines versioned manifest, bounded entries and safe restore, not encryption or storage-provider integration. Export consistent local state: identity public descriptor and authority proofs, current local Private User Space and membership/discovery refs, necessary epoch keys for live content, current committed documents and attachments, pending edits/recovery copies and lifecycle/checkpoint evidence. No root seed, recovery phrase or reusable device/transport private keys in the standard archive. No backup password, KDF, age container or custom encrypted format. External storage protection is wholly user/app responsibility.

**Security boundary:** the archive contains readable content and may contain Space encryption keys and sensitive metadata. Anyone obtaining it can read exported data and potentially decrypt related captured ciphertext, including content encrypted under exported keys. Explicit user confirmation/warning before export; never automatically send archives to network or logs. Restore is staged in a separate namespace; reject traversal, symlinks/hardlinks, duplicate/unexpected entries, decompression/size abuse, corrupt lengths/digests or incompatible versions. Digests detect corruption, not authenticity against a malicious archive creator; validate embedded authenticated records independently and never trust archive metadata as authority. Data-only import may recover local data without root phrase but cannot assume the original identity; identity restore requires root phrase or authenticated existing identity admin. Validate current security state before any publication; no restored revoked access. Failed/interrupted restore leaves existing state intact. Backups are external, potentially stale copies: pruning does not erase them.

## 7. Privacy and deployment gates

Use Veilid default privacy routing and safety; route availability varies. Do not deliberately weaken defaults or silently fall back, even for repair. Application-layer encryption never disabled. Minimize metadata; no plaintext user names or app content in diagnostics; peer IP/timing/record size may still be observable; no guarantee of anonymity. Avoid unbounded caches of decrypted secrets. Browser same-origin/XSS protection is consuming app responsibility; browser quota eviction and key protection limits documented. No external telemetry. Independent review of threat model, authorization, cryptographic construction, dependencies and implementation before production; disclose known residual risks and security contact/release process.

### Proposed C62 publication preflight (G2/G5)

Existing notes revisions are local-only. The Rust SDK reports this explicitly
and exposes the retained revisions through its recovery API. Local snapshot
frontiers and change tokens identify recovery material. They establish no
authenticated Space, device or content grant.

For future shared edits, persist an immutable binding alongside each pending
intent in the same commit as the document update. The binding must identify
the Space and document, author user and device, accepted Space authority
head, accepted identity registry head, key epoch and exact authored Loro
operation span. The wire encoding and actor-binding proof remain gate work.
Only the reviewed authority reducer may provide the publication preflight
with validated state. Application flags, routing keys and ordinary local
storage records cannot assert that a revocation was authenticated.

Evaluate the entire candidate batch against accepted authority immediately
before transport submission. If validated revocation invalidates the device
or grant, return a structured authorization reason and preserve all affected
revisions locally. An unresolved fork, missing proof, stale accepted head or
unavailable current epoch must block submission with its own reason. Never
infer revocation from network absence. A reconciled local head supplies a
check against known evidence and carries no global freshness guarantee.

Coalescing may share stored snapshot material while retaining each pending
edit's attributable operation span and authority binding. If a candidate
snapshot contains affected operations and their dependents, block the
combined submission until the reviewed admission and recovery rules can
separate them. Re-evaluate authorization after any relevant local head
change and before dispatch. G3 must establish cancellation semantics for
transport queues, or the sensitive path must use immediate online submission.

C62 requires a controlled sender that records calls and signed authority
fixtures from the reviewed validator. Exercise two distinguishable edits,
restart, then deliver a validated revocation before submission. Assert the
specific authorization reason, both recoverable revisions and zero sender
calls. Repeat with and without coalescing. Also verify that stale, invalid or
forked evidence cannot grant publication permission or silently discard data.

### Controlled implementation of the approved revocation policy

The C62 harness starts from a trusted synthetic identity-registry checkpoint.
For the supported successor, the signed predecessor field is the raw
32-byte VLD0 hash of the accepted checkpoint bytes. The harness resolves
the verification key from the checkpoint's designated administrator and
checks the identity, generation, successor sequence and predecessor before
accepting the evidence. It separately rejects a valid signature made by a
different key, signed wrong-issuer and stale-sequence inputs, and a signed
wrong predecessor.

The harness persists the accepted canonical bytes and signature in one
TableStore record. It verifies stored evidence when reading it for
publication. An identical signed body is idempotent. A second valid,
different successor to the same checkpoint persists fork evidence and
blocks both branches for publication. The controlled sender is a recorder
and produces no network traffic. It records work on the separate
pre-revocation positive control, then records zero calls after validated
revocation or fork, for both combined and separate edit batches.

The fixture uses one successor slot, two known devices and a trusted local
document-to-device binding. Production bootstrap, proof before trusting
that binding, traversal across multiple accepted revisions, persistent
recovery from authority forks and handling a failed authority commit remain
G2 work. G3 still owns dispatch and queued-write cancellation semantics.
