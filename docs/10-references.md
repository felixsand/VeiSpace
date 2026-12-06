# VeiSpace — Technical references

Checked 2026-12-06 where noted. Links to moving documentation are not dependency pins. Select and record exact versions during P1/G0. These sources establish dependency capabilities and standards, not validation of the proposed system or its security.

| ID | Primary reference | Relevance |
|---|---|---|
| R1 | [Veilid Developer Book: DHT](https://veilid.gitlab.io/developer-book/concepts/dht.html) | Record key derived from owner/schema, 1 MiB total including schema, immutable schemas, per-subkey writers; checked |
| R2 | [Veilid ValueData source](https://docs.rs/veilid-core/latest/src/veilid_core/veilid_api/types/dht/value_data.rs.html) | 32,768-byte maximum subkey value; checked |
| R3 | [Veilid DHTSchema](https://docs.rs/veilid-core/latest/veilid_core/enum.DHTSchema.html), [VeilidAPI](https://docs.rs/veilid-core/latest/veilid_core/struct.VeilidAPI.html) | Writer schemas and 1,024 subkeys; record key derivation and routing APIs; checked |
| R4 | [Veilid TableStore](https://docs.rs/veilid-core/latest/veilid_core/struct.TableStore.html), [Veilid cryptography/storage](https://veilid.com/documentation/cryptography/) | Persistent key-value storage, native SQLite/browser IndexedDB and platform protection; checked; actual commit/flush semantics require tests |
| R5 | [Loro Rust API](https://docs.rs/loro/latest/loro/index.html), [Loro repository](https://github.com/loro-dev/loro) | Version vectors/frontiers, incremental export/import, snapshots and shallow snapshots; MIT license; checked |
| R6 | [RFC 8949: CBOR](https://www.rfc-editor.org/rfc/rfc8949.html) | Binary format and deterministic encoding requirements |
| R7 | [RFC 8610: CDDL](https://www.rfc-editor.org/rfc/rfc8610.html) | Schema notation; not a substitute for semantic validation |
| R8 | [NIST FIPS 203](https://csrc.nist.gov/pubs/fips/203/final) | Future PQ migration reference only; not initial dependency |
| R9 | [NIST FIPS 204](https://csrc.nist.gov/pubs/fips/204/final) | Future PQ migration reference only; not initial dependency |
| R10 | [UniFFI foreign language bindings](https://mozilla.github.io/uniffi-rs/latest/tutorial/foreign_language_bindings.html) | Swift and Kotlin code generation; checked |
| R11 | [wasm-bindgen guide](https://rustwasm.github.io/wasm-bindgen/) | Proposed Rust-WASM to JS binding mechanism |
| R12 | [Flutter Rust Bridge package API](https://pub.dev/documentation/flutter_rust_bridge/latest/) | Native and web bridge support, async and streams; checked; exact build modes need validation |
| R13 | [Flutter WASM support](https://docs.flutter.dev/platform-integration/web/wasm), [Flutter supported platforms](https://docs.flutter.dev/reference/supported-platforms) | Browser-specific Dart WASM and JS fallback considerations; checked |
| R14 | [RFC 8878: Zstandard](https://www.rfc-editor.org/rfc/rfc8878.html) | Lossless compression format candidate |
| R15 | [RFC 5869: HKDF](https://www.rfc-editor.org/rfc/rfc5869.html) | Key derivation reference only; prefer reviewed native Veilid mechanism, no backup KDF |
| R16 | [Veilid license](https://gitlab.com/veilid/veilid/-/blob/main/LICENSE) | Upstream project identifies MPL 2.0; checked; verify exact pinned source and dependency notices |
| R17 | [Veilid core Rust API](https://docs.rs/veilid-core/latest/veilid_core/index.html), [Veilid RPC protocol](https://veilid.com/documentation/rpc/) | Mobile/desktop/browser WASM, DHT eventual updates and routing; checked |

| R18 | [Veilid RoutingContext](https://docs.rs/veilid-core/latest/veilid_core/struct.RoutingContext.html), [Veilid DHTTransaction](https://docs.rs/veilid-core/latest/veilid_core/struct.DHTTransaction.html) | Candidate native DHT watch, flush, transaction, inspection and write APIs; verify exact pinned behavior |
| R19 | [Veilid Core features](https://docs.rs/crate/veilid-core/latest/features), [Veilid ProtectedStore](https://docs.rs/veilid-core/latest/veilid_core/struct.ProtectedStore.html) | Candidate crypto, native secret storage, mock/virtual network features; no claim of usable PQ feature |
| R20 | [Rust tar](https://docs.rs/tar/), [minicbor](https://docs.rs/minicbor/), [bip39](https://docs.rs/bip39/) | Candidate established archive, CBOR and mnemonic implementations; pin and validate supported targets |
| R21 | [Flutter Rust Bridge](https://cjycode.com/flutter_rust_bridge/), [tracing](https://docs.rs/tracing/), [proptest](https://docs.rs/proptest/) | Generated native/web binding, local diagnostics and property tests; verify versions |

## Distribution consideration

Veilid upstream is MPL 2.0, while Loro upstream is MIT. The proposed MIT OR Apache-2.0 license for original library code does not relicense third-party code. MPL-covered source files and modifications retain applicable MPL obligations when distributed; assess the actual integration, notices and source availability requirements at G0/G7. This is a technical licensing flag, not legal clearance. Audit all direct/transitive dependencies, generated bindings and packaged artifacts against exact pinned versions. No dependency versions or measured compatibility are asserted by this reference list.
