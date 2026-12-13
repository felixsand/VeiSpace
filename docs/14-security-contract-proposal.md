# Batch 12 — Security contract for review

Status: ADR-053 product policies approved; technical construction proposed.
G1/G2/G4/G5 remain open. No production wire registration or network enablement.

## G1: proposed exact transcript profile

Use pinned Veilid VLD0 APIs for signing, verification, hash, DH and AEAD.
Use BIP39 English 24 words, canonical single ASCII spaces, raw 32-byte entropy
(not PBKDF2 wallet seed), no passphrase. HKDF-SHA256 salt ASCII
`veispace.recovery.v1`, info ASCII `root-signing-seed`, output 32 bytes.
Derive Ed25519 public key using pinned dalek only if reviewed; validate imported
pair using Veilid. Independently generate device signing and DH credentials;
transport credentials separate. Entropy failure aborts. Root never persisted.

Proposed deterministic CBOR profile: RFC 8949 core deterministic encoding,
definite lengths, shortest integers, ascending unsigned numeric map keys,
no floats, tags, duplicate keys or unknown fields in v1 signed objects.
Reject noncanonical input before verification, with bounded decoding.
Common signed map: 0 version (1), 1 suite (byte string ASCII VLD0),
2 operation (unsigned), 3 scope (32-byte string), 4 generation (u64),
5 sequence (u64), 6 predecessor (32-byte string), 7 issuer (32-byte public
key), 8 payload (operation-specific map). Sign canonical map bytes using
Veilid sign; hash same bytes for revision ID. Signature outside map.
Proposed operation numbers: 1 registry link, 2 revoke, 3 admin transfer,
4 root reset, 5 Space admission, 6 removal, 7 role, 8 admin transfer,
9 ownership transfer, 10 emergency takeover, 11 epoch activation,
12 successor acceptance, 13 device possession, 14 root migration.
Payload layouts and exact VLD0 byte/nonce/tag sizes require source review;
these numbers are reserved proposals, not registered wire identifiers.
User ID proposal: VLD0 hash of deterministic CBOR array ["veispace.user.v1",
initial suite bytes, initial root public key bytes]. Keep initial ID through
verified migration. Do not hash display strings. Separate proof operation
and bind digest of complete proposed transition for successor acceptance.

Envelope proposal: authenticated issuer signs scope, epoch, authority head,
recipient identity and device, both DH public keys, nonce and ciphertext.
Use Veilid generate_shared_secret with canonical domain context binding those
identifiers and keys; AEAD associated data binds same context excluding
ciphertext. Verify issuer and recipient eligibility before decrypting.
Fresh random epoch key and nonce; no deterministic encryption. Review nonce
collision budget, per-key message cap, exact payload layouts and parser limits
before registering suite. No independent PQ suite; authenticated migration.

## G2: reducer contract

Trust anchor independent of mutable history. Verify scope, suite, generation,
predecessor, sequence and issuer eligibility before mutation. Exact replay
idempotent; missing predecessor held bounded; valid siblings quarantine both
branches and descendants, never choose by timestamp or hash. Invalid signatures
are not fork evidence. Persist authenticated fork evidence before publication.
Identity link requires admin authorization and target possession; revoke only
specified device, never re-use revoked credentials. Transfer requires current
admin and successor proof. Root reset invalidates all prior device credentials;
no automatic Space admin grant. Space ownership transfer requires successor
acceptance and changes former Owner to ReadWrite. Root takeover binds current
Owner and referenced authority; cannot reverse valid ownership transfer.
Root migration requires independently trusted continuity evidence; if only
compromised root can authorize, quarantine or create new identity. Exact
recovery proof and competing reset resolution require review.

Epoch rotation on admission, removal, affected revocation/reset, compromise
or manual rotation; not routine device addition or downgrade retaining read.
Known invalid epoch blocks new publication; local edits remain. Only designated
active Space admin issues epoch. Bind activation to authority head, relevant
registry heads and eligible recipient set. Revalidate before each submission;
no deferred sensitive write without verified cancellation semantics. Retain
provenance for pending edits; quarantine content whose authorization is defeated,
rebuild from validated history, never silently delete local work. No global
freshness claim. Exact Loro actor/snapshot provenance and fork recovery open.

## G4/G5: recovery and activation

Identity-only recovery without data source; archives remain plaintext TAR with
warning, no root or reusable device private credentials. Browser localStorage
is not hardware-backed protection; disclose XSS, eviction and storage loss.
Stage generation-specific secret and public evidence, read back and validate,
commit active pointer and matching outbox in one TableStore transaction, recover
only committed complete generation. Preserve prior readable local work. Never
silently fall back on missing current key. Retire orphaned material only after
verified activation and retention checks. Local high-water mark detects some
stale state, not whole-store rollback; fresh device reports unknown freshness.
No cross-store atomicity claim. ACK only after verified persistence.

## Exit evidence (not yet satisfied)

- G1: independent review of exact payload layouts, API semantics, entropy,
  nonce budget and bounded decoder; native/WASM known-answer and malformed vectors.
- G2: permutation tests for siblings, reset/transfer races, revoked publishers,
  recipient eligibility and provenance; C62 zero submissions and retained edits.
- G4: possession/replay/expiry, stale archive, root migration and all-device loss.
- G5: terminate at every staging/commit/retirement boundary; test native and
  browser production backends, quotas, writer exclusion, ACK and causal pruning.

Batch 12 code only extends the test registry with persisted signed history and
orderly restart replay. It does not implement this proposed wire profile,
atomic epoch activation, root migration, fork reconciliation or production gates.

The Batch 13 fixture follows the proposed activation order on a bounded,
two-generation local test profile. It reads back the staged ProtectedStore key,
replays the candidate authority and checks the matching commitment and outbox.
It then stages the authority history, encrypted outbox, commitment and active
pointer together in one TableStore transaction. An explicit rollback leaves
the previous generation active. A committed generation survives orderly reopen
and fails closed if its secret is absent. Registry eligibility, persistent
freshness evidence, power-loss qualification and production store behavior
remain part of G2/G5 exit evidence.

Batch 14 adds a separate single-identity activation fixture. The designated
Space admin signs the Space scope and authority head, its own device key,
the replayed registry head, the exact eligible device list, and a digest of
the random epoch key. Verification compares the device list and head against
the currently replayed registry before accepting the signature. A known fork
or later revocation blocks the activation. The historical positive control
checks that the signature was valid against its original registry revision.
The fixture keeps registry and activation evidence in separate test records
and holds the comparison key in memory across reopen. Production activation
still needs authenticated multi-identity roster composition, recipient
envelopes, durable activation and freshness evidence, and a reviewed encoding.

## Batch 18 envelope review

The Veilid 0.5.7 VLD0 source defines a 32-byte shared secret, 24-byte
nonce, 64-byte signature and 16-byte AEAD overhead. Its DH implementation
rejects non-contributory shared secrets. The fixture fixes the envelope
to deterministic CBOR `[1, bstr(24), bstr(48), bstr(64)]`, in nonce,
ciphertext, signature order after the version. The 48-byte ciphertext
contains the encrypted 32-byte epoch key and tag. All 144 bytes must
match the expected layout before any field is copied or verified.
The native and WASM exchange test exercises this decoder and checks
truncation, trailing bytes, unknown version, tampering and wrong keys.

The signature and AEAD bind fixture context including the authority,
activation, publisher, recipient and both DH keys. Production must
independently reconstruct that context from verified invitation,
membership and key-possession evidence. The test supplies those
associations in-process. The signed transcript still uses the fixture's
typed CBOR serialization. The final specification must register its
context fields, canonical encodings, suite/version binding, exact signed
bytes and known-answer vectors. The review also needs a key lifetime and
nonce budget, an explicit key-rotation policy and replay handling across
restart. The existing independent G1 review remains open. This test
does not enable Flutter publication or invitation acceptance.

### Invitation proof and activation proposal

1. The designated Space administrator signs a targeted offer with a fresh
   random invitation identifier, Space, authority head, target identity,
   role and expiry. The offer contains no epoch key. The recipient checks
   the trusted Space authority and offer signature.
2. The recipient signs acceptance over the offer digest and its approved
   device binding, including the DH public key. Authenticate the device
   against the target registry and verify possession of both its signing
   and DH credentials before activation. A candidate DH challenge should
   bind the offer digest and intended device, be single-use and expire with
   the offer. Confirming a signature alone leaves DH possession unverified.
3. Recheck expiry, current registry, current authority and revocation when
   admitting. Persist invite consumption and the accepted membership
   revision together. A retried matching acceptance returns the original
   outcome. A competing acceptance for that identifier fails.
4. Rotate the epoch on admission and issue the envelope from the committed
   activation. Bind the acceptance digest and both trusted key associations
   into the registered transcript. Reject substituted keys, cross-Space
   replay, changed roles and obsolete authority before key release. A valid
   receipt identifies a persisted delivery independently of DHT write
   completion.

These fields and transitions are candidates for the G1/G2/G4 review.
