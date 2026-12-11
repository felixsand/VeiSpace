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
