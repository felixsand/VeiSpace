# Identity bootstrap — candidate review record

Status: proposed, not approved. P3.1/P3.2; ADR-009, ADR-030, ADR-051/052;
G1/G2/G4 remain open. See security section 3 and protocol identity records.

## Candidate experiment

Use independent ephemeral VLD0 signing keypairs for root and initial device.
Two domain-separated fixture transcripts bind both typed public keys, version
and suite. Root signs authorization; device signs possession. Tests verify
both proofs and reject substitution of either key, wrong signer and cross-domain
reuse. The fixture uses CBOR arrays and public-key display strings only to
exercise pinned APIs; these are not registered encodings or identity IDs.
No network, persistence, seed handling or authority state transition is enabled.

## Review decisions required before production

| Decision | Required evidence |
|---|---|
| 256-bit seed and 24-word representation | Reviewed mnemonic, checksum, entropy and deterministic root derivation; native/browser known-answer vectors |
| Stable identity ID and root public descriptor | Registered domain, suite, key encoding and hash input; substitution and migration tests |
| Device credential and possession | Distinct signing/encryption/transport keys, canonical transcript, challenge/replay context, root authorization and initial admin binding |
| Platform key storage | ProtectedStore capability and failure semantics, browser limitations, atomic bootstrap and interrupted restart tests; no root retention |
| Registry genesis/reset | G2 generation and predecessor rules, fork quarantine, fresh device on recovery, no implicit Space administration |
| Recovery | G4 pairing and recovery rules; no phrase-derived discovery or reusable device keys in archives |

Acceptance: independent review of exact algorithms and pinned APIs; bounded
canonical decoding and negative vectors; native/WASM parity; no secret logging;
no silent downgrade; crash-safe device persistence; explicit unsupported-platform
behavior. The fixture is not a credential verifier and does not close any gate.

## P3.2A — recovery derivation candidate (G1 review pending)

Propose BIP39 English, 256-bit entropy and 24 words, using a maintained
library for encoding, checksum and decoding. Candidate input to HKDF is
recovered raw 32-byte entropy, NOT the BIP39 64-byte PBKDF2 wallet seed.
No optional passphrase in this candidate; no silent normalization or
fallback to another suite. Review whitespace and Unicode policy explicitly.
This choice is not yet approved and is not a wallet interoperability claim.

The executable fixture uses HKDF-SHA256 (hkdf 0.12.4, sha2 0.10.9),
synthetic entropy 00 through 1f, salt ASCII `veispace.fixture.recovery.v1`,
and exact ASCII info `root-signing-seed` or `other-purpose`, output 32 bytes.
Expected outputs respectively:

- `90358a1eb8475be46c311c3ccdd25c0c6e3574ef96f6dd3319ddb1fa5101d402`
- `015eb793f60c49e48f89e81a7547f25ef48fc64b099b1886afdc33341bf76143`

Fixture labels are deliberately not production domains. The output is not
yet a VLD0 private key. Review the pinned Veilid deterministic key import
or derivation API and key representation before connecting this output to
signing. Device keys must remain independently generated, not derived from
root entropy. No new runtime dependency or public API is introduced.

Use Zeroizing for fixture input and output buffers; this does not prove
zeroization of HKDF internal state, compiler copies, browser/FFI strings or
runtime memory. Production review must address those separately.

Remaining acceptance: maintained mnemonic library selection and pinned
license review; 24-word roundtrip, checksum and unknown-word rejection,
length and normalization bounds; deterministic VLD0 public descriptor and
independent device keys; entropy source failure handling; native/browser
vectors and no persistence/logging of secrets. No gate closure implied.

## P3.2B.1 — mnemonic representation candidate

Select exact bip39 2.2.2 as a proposed test-only dependency, with English,
std and zeroize support. Review resolved transitive dependencies and licenses
before acceptance. Canonical input is exactly 24 lowercase ASCII words,
separated by single ASCII spaces, at most 215 bytes; no normalization,
passphrase or alternate language. Library validates vocabulary and checksum.
Synthetic all-zero entropy must encode as 23 `abandon` words followed by
`art`; roundtrip must preserve entropy and candidate HKDF output. Reject
unknown words, checksum errors, wrong length, case and whitespace variants.
Zeroizing buffers and library zeroize support are best-effort, not proof
of complete secret erasure. No real entropy generation or VLD0 import yet:
review pinned APIs and entropy failure semantics before those steps.


## P3.2B.2a — platform entropy candidate

Use existing locked getrandom 0.2.17 as a direct test dependency on native
and WASM (existing JS feature on WASM). Propagate entropy source errors;
never substitute deterministic bytes. Exercise fresh entropy, mnemonic
roundtrip and recovered HKDF seed equality without logging secrets.
Distinct random samples are a smoke check, not an entropy quality proof.
No device or root key is created by this fixture. G1 review must confirm
whether Veilid-native randomness should replace this candidate.
Deterministic VLD0 import remains blocked on exact pinned API evidence.

### Batch 02 candidate integration (G1/G2/G4 open)

Pinned Veilid 0.5.7 source inspection: `crypto/crypto_system/vld0/mod.rs`
uses Ed25519 32-byte signing seeds, public keys from `verifying_key`, and
prehashed, context-bound signing. Its typed key constructors copy bytes.
Use its already locked ed25519-dalek 3.0.0 only to derive the public key;
all proof signing and verification remain Veilid operations. This is a
proposed narrow dependency exception, not an approved production suite.
The candidate public identity is the typed root public key, not a registered
user identifier. Proofs bind root and device keys in separate domains;
challenge freshness, registry generation and canonical decoder remain open.

ProtectedStore native uses keyring or configured disk fallback; WASM uses
localStorage. The fixture stores only an independently generated device
secret, verifies the readback against its public key, and removes it.
It does not establish secure browser storage or restart durability. Veilid
byte containers and internal signing copies are not proven zeroizing.
No root phrase or root seed is persisted. The bootstrap state model blocks
activation when either record is absent or verification fails; actual
cross-store interruption recovery and public credential persistence remain
unimplemented. Do not silently delete orphaned secrets or overwrite an
existing identity. Production activation remains blocked by review.

### Batch 03 — persistent fixture and registry semantics

Candidate public tuple in TableStore contains root/device keys and two proofs;
ProtectedStore holds only device secret. Reopen checks both records, keypair
and signatures before Ready. Secret-only state remains interrupted; malformed
or mismatched state blocks activation. Test uses orderly shutdown/reopen, not
process termination. Storage errors are not fully modeled. Public tuple is
fixture-only, not a bounded production decoder. Registry semantic model uses
synthetic device IDs, bounded history, one admin, targeted revocation and
explicit transfer; caller authentication and successor acceptance are not yet
implemented. No network use, reset reconciliation, or production integration.
G1/G2/G4 remain open (ADR-009/030/031/051).
