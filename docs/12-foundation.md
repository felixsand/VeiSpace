# Milestone 1 — local engine foundation

Scope covers P1 and the local create, edit, commit and restore path of P2.
Traceability: FR-09/13/23, NFR-03/04/07/08, ADR-009/013/017/021/040/041/046/049/050/051,
G0 and the local durability portion of G5. This example operates on one local
note under an application-specific namespace. It has no shared identity,
membership, authorization, publisher or network replication.

## Build and run

Use the repository root unless a command changes directory. Install rustup,
Flutter 3.35.7 (Dart 3.9.2), a C/C++ toolchain and pkg-config. Linux Flutter
also requires clang, CMake, Ninja, GTK 3 development files and an unlocked
Secret Service keyring. Use a fresh clone with its Cargo and Dart lockfiles.

```sh
rustup show active-toolchain
(cd bindings/dart && dart pub get --enforce-lockfile)
(cd examples/flutter_notes && flutter pub get --enforce-lockfile)
cargo build --locked --workspace
cargo test --locked --workspace
(cd examples/flutter_notes && flutter run -d linux)
```

Choose **Create document**, enter text, select **Save**, wait for **Saved
locally**, then quit and relaunch the same application. Startup reads the
existing snapshot. The application opens storage before enabling writes.
Errors retain the draft in the running editor.

```sh
cargo install wasm-bindgen-cli --version 0.2.130 --locked
ci/web.sh
(cd examples/flutter_notes && flutter build web --no-web-resources-cdn)
```

Serve the contents of `examples/flutter_notes/build/web` on a secure origin
(HTTPS or localhost). Send `Cross-Origin-Opener-Policy: same-origin` and
`Cross-Origin-Embedder-Policy: require-corp`. Use the same browser profile and
origin on restart. The example uses a Web Lock for a single editor per origin.
Browser storage eviction and user-cleared site data can remove all local state.

The source bundle includes the generated Dart and Rust bindings. Regeneration
with the pinned tools produced byte-identical files. To regenerate after an API edit:

```sh
cargo install cargo-expand --version 1.0.118 --locked
cargo install flutter_rust_bridge_codegen --version 2.11.1 --locked
flutter_rust_bridge_codegen generate
ci/check.sh
ci/test-web.sh
ci/generate-uniffi.sh
```

`ci/test-web.sh` uses Python Playwright 1.62.0 and Chromium. Install the browser with
`python3 -m playwright install chromium` or set `CHROME_BIN` to an installed executable.

## Data path and local format

The Rust core owns Veilid startup/shutdown, optional explicit attach/detach,
TableStore, and a Loro text document. Startup leaves the engine detached.
All Flutter calls use one serialized engine instance. Opening a document
reads the stored bytes and asks Loro to decode a snapshot. Failure stops the
operation. Creating an existing note returns an error.

A save edits a private working copy and exports a full Loro snapshot. The
engine stages that snapshot in column 0 and a pending record with a fresh
16-byte VLD0 change token in column 1 of the same TableDB transaction. Both
columns use the local note ID as their key.
Only commit success returns success to the caller. Repeated edits share the latest full snapshot, which retains the Loro history
needed to recover each recorded revision. The marker has no network encoding and
confers no publication authority. No background operation removes it.

The example caps new text at 256 KiB UTF-8 and stored snapshots at 2 MiB.
These local limits include retained Loro history in the snapshot budget.
They are provisional example admission limits under ADR-008. The engine
does not truncate or compact to make an edit fit. Only locally produced
snapshots are accepted through the app; the SDK exposes no peer import.

## Dependency inventory

| Component | Pin | Declared license | Capability used |
|---|---|---|---|
| veilid-core / veilid-tools | 0.5.7 / 0.5.7 | MPL-2.0 | Typed startup config, explicit lifecycle, ProtectedStore, TableDB transactions, VLD0 entropy |
| keyvaluedb-sqlite / keyvaluedb-web | 0.1.8 / 0.1.8 | MPL-2.0 OR MIT OR Apache-2.0 | Veilid-selected native SQLite and browser IndexedDB backends |
| loro / loro-internal | 1.20.0 / 1.20.0 | MIT | LoroText Unicode editing, snapshot export and validated snapshot import |
| flutter_rust_bridge runtime, generator, Dart package | 2.11.1 | MIT | Generated async Rust, Dart FFI and browser entry points |
| uniffi | 0.29.4 | MPL-2.0 | Host Swift and Kotlin version-call scaffolding |
| wasm-bindgen crate and CLI | 0.2.130 | MIT OR Apache-2.0 | Browser and Node glue and TypeScript declaration generation |

The first fresh resolver run selected veilid-tools 0.5.8 for core 0.5.7;
socket helper signature changes broke compilation. An older Loro facade also
resolved a newer internal crate with incompatible methods. The final lock
keeps the matched implementations. Preserve the lockfile and exercise both
targets on updates. Rust 1.94.0 is pinned with clippy, rustfmt and
wasm32-unknown-unknown. CI exports the transitive Cargo license inventory
from `ci/licenses.py`; release notices and redistribution review remain open.

Veilid supplies VLD0 signing, verification, key exchange, hash and AEAD
operations. Application code uses its native entropy service for change
tokens. The test uses an ephemeral key pair to exercise signing and rejection
of altered bytes. No production signature format or encryption suite is frozen.
Native keyring fallback is disabled in the application. The Rust process test
explicitly uses Veilid's file fixture in a temporary directory. The pinned
browser ProtectedStore uses localStorage in the window context; same-origin
scripts can access it. IndexedDB, quota policy and origin isolation have
different properties from OS-protected native storage.

## Executed verification

Test host: x86_64 Linux, Rust 1.94.0, Flutter 3.35.7, Dart 3.9.2.
The browser runtime was Chromium headless shell 140.0.7339.82, using a local
HTTP origin with isolation headers. The executable evidence below is for this
source revision. Hosted CI and physical devices were not used.

| Check | Command or entry point | Observed result |
|---|---|---|
| Rust workspace | `ci/check.sh` | rustfmt, Clippy with warnings denied, native workspace build and tests passed. Both WASM binding crates built. |
| Document semantics | `cargo test --locked --workspace` | Four tests passed: Unicode snapshot round-trip, malformed snapshot and oversized edit rejection, native backend capability checks, and post-commit process restart. |
| Native transaction and restart | Rust child process in `reopen_keeps_latest_snapshot_and_pending_token` | Signed fixture verification passed and altered bytes were rejected. A staged replacement of both columns was rolled back. After the writer exited without shutdown, a fresh engine recovered the last committed text and pending token. |
| Veilid capabilities | `veilid_local_capabilities` | ProtectedStore save/read/remove passed on the isolated file fixture. Attach/detach succeeded with bootstrap and transport endpoints disabled. Local record key derivation repeated deterministically. DFLT rejected 1,025 subkeys. ValueData accepted 32,768 bytes and rejected 32,769. |
| Linux Flutter | `flutter analyze`, `flutter build linux --debug`, bundled library with `dart run tool/native_smoke.dart version` | Analysis passed. The application bundle built and the generated native bridge returned the core version. The host blocks Unix sockets used by Secret Service, and production initialization returned a storage startup error here. The example kept writes disabled. The Linux CI job exercises that path in two Dart VMs with an unlocked test-session keyring. |
| Browser Flutter | `ci/test-web.sh` | The generated web binding saved and restored a note across two Chromium processes sharing a fresh profile. The built Flutter UI independently created, edited and saved text, closed, relaunched and displayed the exact saved text. CanvasKit, app assets and WASM were served locally. |
| Other SDK smoke | UniFFI 0.29.4 and wasm-bindgen 0.2.130 | Generated Swift and Kotlin bindings compiled and returned 0.3.0 against the Linux shared library using Swift 6.0.3 and Kotlin 2.2.21/JNA 5.15.0. TypeScript 5.9.3 compiled the generated declarations and Node executed the version call. |

The browser and native tests each use real Veilid storage. A successful
restart checks acknowledged local commits under these conditions. It does
not measure power-loss guarantees, quota eviction resilience or shared
authorization. The [Cargo license inventory](foundation-cargo-licenses.csv)
records the resolved graph across targets and build tools; it is broader
than the set of libraries linked into any single binary.

## Open gates and next work

- **G0 / platform support.** Record device builds for Android, iOS, macOS
  and Windows. Validate mobile native initialization, keychain access,
  suspension and restart. Version-only Swift/Kotlin/TypeScript bridges do
  not expose document operations. Test storage denial and browser privacy
  modes on each supported browser before advertising support.
- **G0 / transport evidence.** The pinned crate has DHT schema, transaction,
  watch, inspection and deferred-write APIs and mock facilities. Local adapter checks cover attach/detach, key derivation and the value/subkey limits.
  Controlled multi-node behavior, native deferred queue cancellation, partition
  outcomes, total-record byte accounting and
  rehydration have not been qualified. No public DHT exercise is part of the
  restart tests.
- **G5 / durability.** Verify pre-commit crash, injected backend failure,
  disk-full and quota errors, abrupt power loss, multi-process writer ownership,
  long histories, corruption recovery and browser eviction. The example has a
  single-writer contract. General multi-writer conflict handling, retention
  of blocked work, pruning and migration need defined and tested semantics.
- **G1–G4/G6/G7.** Review native envelope construction, signature transcripts,
  authority and actor provenance, discovery, recovery, wire interoperability
  and release obligations as specified in the gate register. Keep local
  fixtures ineligible for publication.

The next ordered work is to close outstanding P1 platform evidence and G5
local failure cases, then extend the local catalog. Distributed synchronization
requires the separate security, discovery and durability gates.

## Follow-up implementation — local writer ownership (ADR-052 / C60)

The Rust engine acquires ownership before Veilid startup. Native builds take a
nonblocking OS file lock in the configured TableStore directory for the
namespace. The lock file stays in place across restarts. Ownership follows
the open file handle, so an abandoned file does not prevent reopening after a
process exit. Browser builds use an exclusive, immediately available Web Lock
for the namespace on the current origin. Closing the tab releases it. Normal
shutdown holds ownership through Veilid shutdown. An unavailable lock service
prevents opening for writes.

Rust callers receive `Error::Busy` on contention. The generated Flutter
`tryInitialize()` returns false for contention and throws for other startup
failures. The existing `initialize()` keeps its success/error contract.
Repeated initialization of the same Flutter engine is idempotent and all its
document calls remain serialized. Separate native processes and browser tabs
must acquire their own ownership before writing. Native storage must reside
on a filesystem that supports OS file locks. All writers must use this engine
version for native exclusion to apply.

C60 coverage is in the native restart test and `ci/browser_smoke.py`. The
native test attempts a second engine open and a competing child-process open
while the owner is alive, then checks the committed document after abrupt
owner exit. The browser test opens a second editor, observes contention, closes
the owner and reopens the contender to read the saved text. These checks cover
ownership and handover for the notes namespace. C62 publication authorization
remains open.

Executed on 2026-12-07: `ci/check.sh` passed (format, Clippy, native builds,
four Rust tests and both WASM binding builds). Flutter analyze and the Linux
debug bundle build passed. The native Dart bridge returned the core version.
`ci/test-web.sh` passed the generated-binding restart test and Flutter editor
contention, handover and process-restart checks in Chromium.

## Local usage and save failure qualification (C59 and C63)

Rust callers can use `Engine::document_usage` to measure a committed note.
The result gives visible text in UTF-8 bytes, the exact length of the
persisted full Loro snapshot, and Loro's retained operation count at the
snapshot's operation-log frontier. The operation count measures Loro
history and is independent of encoded size. The storage limit still applies
to the snapshot export. Browser origin quota and physical disk usage are
separate backend properties.

The native tests exercise process exit immediately before and after the
TableStore commit, SQLite transaction rejection and retry, and exhaustion
of the snapshot budget while visible text stays constant at the measurement
points. The browser test injects an asynchronous IndexedDB request error
and a synchronous quota error when writing the pending marker. It checks
failure feedback, draft preservation and restoration after restart.

This revision carries a local patch to keyvaluedb-web 0.1.8. The original
backend could return a synchronous enqueue error while allowing the earlier
snapshot request to commit. The patch aborts on enqueue errors and awaits
terminal transaction completion or abort. See the [patch provenance and
downstream build requirement](../vendor/keyvaluedb-web/VEISPACE.md).

Power-loss testing, physical disk exhaustion, actual browser quota
exhaustion and origin eviction remain open G5 qualification items.

The 2026-12-11 verification used Rust 1.94.0 and headless Chromium
140.0.7339.82. Seven native core tests passed, including the process exits,
SQLite rejection and snapshot-limit case. Both Rust WASM bridges built.
A separate generated-Dart bridge probe passed both IndexedDB rejection
cases and restored the original text after a fresh browser process.
The Flutter web build and the Playwright editor tests passed as well.
After both injected failures, the editor kept the draft and reported the
write error. Reopening the browser restored the previously saved text.

## Local pending revision recovery (C62)

Each successful save records its Loro frontier in the same TableStore
transaction as the full snapshot. Rust callers can count the pending revisions
and recover one revision's text by index, oldest first. An edit that replaces
all visible text still leaves the earlier saved revision available after
restart. A save at the same frontier does not add a duplicate revision.

The pending record has a version prefix and uses Loro's frontier encoding.
The current cap is 256 KiB for the record. A budget rejection preserves the
last committed snapshot and revision list. On first read, a legacy 16-byte
marker represents the current snapshot as a baseline revision. The next
save upgrades the marker atomically. Legacy save boundaries were never
recorded, so the API enumerates the legacy baseline and subsequent saves.
Opening and editing the same store with an older engine would replace the
revision index with a legacy token.

This implements the local recovery part of C62. Signed revocation evidence,
per-edit authorization provenance, the publication block reason and the
coalescing control still need G2/G5 integration. The frontier list is local
recovery metadata and confers no publication authority.

The workspace verification passed eight Rust tests, including the native
process restart and legacy upgrade. Formatting, Clippy, native builds and
both Rust WASM builds also passed.
The generated Dart browser restart and Flutter web editor regression
suite also passed. Revision enumeration and recovery are Rust APIs in
this step.

### Local publication status

Rust applications can call `Engine::pending_publication()` to distinguish an
empty store from locally recoverable work without a shared Space binding.
The non-mutating check reports invalid pending metadata as a storage-state
error. Tests verify the status after restart, both saved revisions, exact
record preservation and continued readability of the latest note on pending
metadata failure.

See [the proposed C62 preflight](05-security.md#proposed-c62-publication-preflight-g2g5)
for the shared authority and provenance inputs. The local-only reason is
available through Rust in this slice. Authenticated revocation, per-edit
author bindings and sender-side enforcement remain G2/G5 work.

`ci/check.sh` passed with nine Rust tests, including the new publication-status
case, along with formatting, Clippy, native builds and both WASM builds.
The generated Dart browser restart and Flutter editor regression suite also passed.

### G1 identity revocation transcript candidate

The native fixture encodes the proposed transcript using Ciborium 0.2.2, a
pinned test dependency already present in the workspace lockfile. It checks
exact bytes against an independently constructed expectation and uses Veilid
VLD0 to verify binding across all ten fields. The fixture also rejects an
alternate integer encoding signed with the original key. The workspace passed
11 Rust tests, formatting, Clippy, native builds and both WASM builds through
`ci/check.sh`. Signature and canonical decoding fixtures ran on native Linux.
This was the first, native-only fixture run. See [the protocol proposal](04-protocol.md#identity-revocation-transcript-candidate-for-g1-review).

### Browser parity for the G1 fixture

`ci/test-authority-browser.sh` runs the transcript tests in real Chromium
through the wasm-bindgen test runner. It is also part of `ci/test-web.sh`.
Use the already pinned wasm-bindgen CLI release 0.2.130, which supplies the
matching test runner, and Playwright Chromium. The direct script is
independent of the Flutter build. The Cargo fixture dependency is
wasm-bindgen-test 0.3.80 and is scoped to the WASM test target.

Both browser fixture tests passed in headless Chromium 140.0.7339.82.
The browser runtime used the same expected CBOR bytes as Linux and verified
the same fixed public key and signature. Both runtimes rejected changes to
the signed fields and rejected noncanonical bytes at the fixture decoder.
The candidate transcript and vector remain review fixtures. Production
issuer-to-key binding, replay and fork handling, and C62 submission checks
remain open.

### Controlled C62 authorization

The approved revocation policy is exercised by the native and browser
authority fixtures. Veilid verifies each signed successor against the
designated administrator's key in a trusted synthetic checkpoint. The fixture
validates a bounded sequence of up to 32 revisions by predecessor digest,
returns a structured result for a missing predecessor without admitting it,
treats replay as idempotent, and blocks publication when it detects two valid
successors at the same sequence. It also rejects descendants after a detected
fork.
The test records submissions as a positive control before revocation.
After a restart and authenticated revocation it gets `DeviceRevoked`,
recovers both edits and records zero calls in both batching modes. It
also verifies out-of-order predecessor handling and that a signed sibling
persists `AuthorityFork` across a further restart. These results qualify the
controlled sender path only. The synthetic authority checkpoint, candidate
wire format, one static administrator key, and local document-to-device
binding are fixtures; this does not implement production authority bootstrap,
fork recovery, or dispatch. The production SDK still reports the notes
profile as local-only, and G1/G2 remain open.

### Candidate authority window extraction (unverified)

P3.2 / ADR-004, ADR-052 / NFR-06 / G1, G2, G5: extract bounded
predecessor and sequence bookkeeping into `authority_window.rs`, reused by
controlled admission and persisted evidence validation. Exact-byte replay and
Veilid signature checks remain in the fixture. Add tests for competing successor
orders, missing predecessors, incorrect sequence and capacity. The module is
compiled only in tests; no wire format, dependency, SDK or production publisher
change. Existing stored fixture evidence format is unchanged; evidence after a
fork is rejected during restoration. No production migration is introduced.

`git diff --check` was run; Cargo is unavailable in this environment, so native,
WASM, formatting, Clippy and bridge checks are not executed. No gate is closed.
Next: run `ci/check.sh` and `ci/test-authority-browser.sh` in the pinned toolchain,
then review root bootstrap, issuer binding and transfer/reset semantics before
promoting the candidate beyond fixtures. Capacity exhaustion and fork recovery
remain design gates; no publication is enabled.

### 01B — Native lifecycle diagnostics and qualification (candidate)

ADR-051/052; NFR-06; G0/G5. User-reported macOS arm64 Rust 1.94.0
results for 01A: 14/14 native core tests in serialized CI, strict Clippy
and native/WASM builds passed; all 5 browser tests passed in installed
Chrome 159.0.8154.59 (0.38 s). Default parallel execution intermittently
failed with Startup/Storage; four-thread execution also passed once.
No root cause established. SDK crates had zero unit tests in that run.

01B bounds the two multi-thread fixture runtimes to two workers each,
retaining parallel test execution and subprocess crash/writer checks.
Native test-only diagnostics identify the failed startup/storage operation
and opaque dependency error discriminant without printing error payloads,
paths, configuration or secrets. Production error mapping is unchanged.
The browser script now runs all core browser tests. A separate stability
script runs ten workspace cycles with four harness threads and stops on
first failure; it is not evidence of production concurrency qualification.
No retry, global lock, dependency change or production security change.

Validation of 01B: shell syntax and archive integrity checked; Rust
compiler, rustfmt, Clippy and native/browser runtime unavailable here.
Run ci/check.sh, ci/test-native-stability.sh and ci/test-authority-browser.sh
on the pinned toolchain. If failures persist, use the operation and variant
markers to narrow investigation; do not infer a resolved lifecycle defect
from a single passing run. G0/G1/G2/G5 remain open as applicable. Next:
resolve any remaining lifecycle failure before root identity work.

### 01C / P3.1–P3.2 candidate preparation

User-reported 2026-12-11 macOS arm64 qualification of 01B: raising soft
file descriptor limit from 256 to 4096 yielded passing CI, ten four-thread
workspace cycles (140/140 core tests), and 5/5 browser tests. Resource
exhaustion is strongly supported, not directly measured. CI entry points
now source a preflight that raises only the soft limit if below 4096,
never lowers it, and fails with guidance if the hard limit prevents it.
This is a development target, not a production requirement.

Added a test-only root authorization/device possession signature experiment
and a proposed review record in docs/13-identity-bootstrap-proposal.md.
No production identity, seed derivation, credential persistence or wire
registration. G1/G2/G4 remain open. Expected counts after this change:
15 native core tests and 6 browser tests. Rust checks not executed in the
editing environment; qualification must be repeated on the pinned toolchain.

### P3.2A — recovery derivation candidate

User-reported 01C qualification on macOS: 15/15 native, 150/150 parallel
regression executions and 6/6 browser tests; CI and preflight passed.
Added test-only HKDF known-answer and domain-separation fixture, with
synthetic inputs and zeroizing input/output buffers. Expected bytes were
independently computed using Python standard-library HMAC-SHA256.
Existing locked crypto versions are now direct dev dependencies; the
workspace lock entry was updated manually and requires Cargo validation.
No mnemonic library or deterministic VLD0 import has been selected or
implemented. G1/G2/G4 remain open. Rust toolchain unavailable in editing
environment; no Rust tests, formatting or Clippy executed here. Expected
counts: 16 native, 7 browser. Next: qualify fixture, review mnemonic and
VLD0 APIs before implementing recovery.

### P3.2B.1 — mnemonic representation candidate

User-reported P3.2A qualification: 16/16 native, 160/160 parallel regression
executions, 7/7 browser, formatting, Clippy and native/WASM builds passed.
ADR-030/051/052, FR-01, G1/G2/G4: add a test-only BIP39 English mnemonic
roundtrip and bounded negative inputs, linked to candidate HKDF derivation.
No runtime API, root key import, persistence or network change. New exact
bip39 dev dependency requires local Cargo lock resolution and license review;
existing lock deliberately retained until Cargo resolves it. Rust unavailable
in editing environment; tests and formatting not executed. Expected counts
17 native and 8 browser. Next: qualify dependency and mnemonic fixture,
then review deterministic VLD0 import and secure entropy generation.


### P3.2B.2a — platform entropy candidate

ADR-009/030; G1 remains open. Added test-only native/browser platform
entropy and recovery roundtrip using existing locked getrandom 0.2.17.
No production API, persistence or network changes. Rust execution pending;
VLD0 deterministic key import and device integration remain outstanding.

### Batch 02 — identity foundation candidate (partial, unqualified)

Prior P3.2B.2a user-reported qualification: 18 native, 180 parallel regression,
9 browser tests passed. Batch 02 adds two test-only cases: deterministic root
reconstruction with independent device proofs and ProtectedStore readback;
fail-closed bootstrap state classification. See docs/13 for source evidence
and remaining security decisions. Direct test dependency ed25519-dalek
3.0.0 is already locked; workspace lock dependency edge updated manually.
Rust tooling unavailable in authoring environment: compilation, formatting,
Clippy and runtime tests not executed. Expected 20 native and 11 browser
cases. Actual credential persistence, restart/crash tests, secure platform
handles, registered identity IDs and production activation remain pending.

### Batch 03 — persistence and registry candidate

Batch 02 user qualification: 20 native, 200 parallel, 11 browser tests passed.
Added two fixture tests for orderly restart across the two-store bootstrap
boundary and single-admin registry semantics. No dependency or production API
changes. Rust unavailable in authoring environment; fmt, Clippy, compilation
and runtime qualification pending. Expected 22 native and 13 browser tests.
Actual process crash, signed registry evidence, successor acceptance, root
reset and integration with Space authority remain outstanding; G1/G2/G4 open.

### Batch 04 — Space authority semantic candidate

FR-06/16, ADR-002/010/011/027/052; G1/G2/G4 remain open. Added test-only
Space role, designated admin, sequential operation, revocation and rekey
publication policy. Identity evidence, successor acceptance, fork detection
and completed rotation are assumed inputs, not verified cryptographic events.
No production APIs, network, key release, persistence or document integration.
The pending-work assertion is a model only; existing controlled sender tests
remain the actual durable pending-work evidence. Ownership transfer and root
reset remain unresolved. Rust toolchain unavailable in delivery environment;
expected native 25 and browser 16 tests, not executed here.

### Batch 05 — local cryptographic composition candidate (G1/G2 open)

Batch 04 user-reported qualification: 25 native and 16 browser tests passed.
ADR-051/052 and G1/G2: test-only VLD0 transfer and successor signatures,
context-bound AEAD, independent random epoch keys and recipient-bound DH/AEAD
experiment with separate ephemeral keypairs and synthetic payload. No network,
production wire format, actual epoch distribution or authority reducer integration.
The fixture does not establish a nonce lifecycle, authenticated envelope issuer,
root takeover, durable publication or crash recovery. Those remain review items.
No dependencies changed. Rust toolchain unavailable in authoring environment;
compilation, formatting, Clippy and native/browser execution pending. Expected
26 native and 17 browser tests, not executed results.

### Batch 06 candidate integration (qualification pending)
P3.3/P5.1, ADR-051/052, G1/G2/G5: extend the local cryptographic fixture to wrap an actual replacement epoch key, sign the envelope context and ciphertext, encrypt a recovered durable pending revision, sign a single-chunk ciphertext manifest, and exercise the existing bounded authority window with competing signed transfer evidence. No network or production API changes. The fixture uses synthetic scope and trusted in-process keys; it is not an authenticated reducer, parser, durable encrypted outbox, recipient authorization implementation or complete manifest format. Pending work is retained; no publication or ACK occurs. Native and WASM execution, formatting and Clippy are pending on the qualification host; Cargo is unavailable in the authoring environment. Next: reviewed transcript binding of predecessor and registry eligibility, persistent reducer and bounded object parser before network use.

### Batch 07 candidate: reusable local publication helpers

FR-06/16, ADR-051/052; G1/G2/G4/G5 remain open. Test-only helpers verify current-head administrator transfer and successor acceptance, seal bounded multi-chunk content, verify signed chunk ordering and decrypt. A separate TableStore fixture slot persists the encrypted record across orderly engine shutdown/reopen; authority and epoch key remain in process memory, not persisted. No peer decoder, registry integration, historical fork detection, durable ACK, or production sender. The explicit blocked flag tests the gate, not automatic fork/revocation propagation. Existing pending revisions remain untouched. Candidate JSON/CBOR formats are not registered protocol formats. No new dependencies. Native/WASM/Clippy/fmt qualification pending; Cargo unavailable in authoring environment.

### Batch 08 — persistent candidate recovery
FR-06/16, ADR-051/052; G1/G2/G4/G5 open. Extend the existing encrypted
outbox test to persist signed transfer evidence and an epoch secret in
TableStore and ProtectedStore respectively. Reconstruct authority by replay
from a separately supplied trusted genesis after orderly reopen; reject missing
records, invalid acceptance, reordered chunks and missing epoch secret while
retaining pending revisions. No production API or network changes. Genesis
trust persistence, rollback detection, atomic cross-store activation, actual
crash testing, rotation and automatic registry revocation remain outstanding.
Rust unavailable in authoring environment; compilation and tests pending.

### Batch 09 — mixed-generation recovery candidate
FR-06/16, ADR-051/052; G1/G2/G4/G5 remain open. The test-only outbox
recovery now requires a local activation commitment over the exact authority
history and epoch secret. Missing activation and a replacement secret written
before activation fail closed. The fixture restores its original in-memory key
for subsequent negative tests. This is not atomic activation, rollback
protection, automatic rotation or registry-backed revocation. No network or
production API changes. Cargo unavailable; native/WASM qualification pending.
Next: generation-specific protected slots and authenticated registry evidence.

### Batch 10 — staged epoch replacement candidate
FR-06/16, ADR-051/052; G1/G2/G4/G5 open. Test-only two-generation
storage separates protected secrets and stages signed successor history,
replacement encrypted outbox and commitment before switching the active
pointer. A caller-supplied minimum generation blocks stale recovery; the
fixture verifies orderly reopen, old administrator rejection, wrong epoch,
missing replacement secret and preserved pending edits. This is not a
registry revocation implementation, durable high-water mark, atomic transaction,
crash test, recipient provisioning or production publication protocol. No new
dependencies. Cargo unavailable; native/WASM/fmt/Clippy qualification pending.

### Batch 11 — signed registry eligibility candidate
FR-06/16, ADR-009/051/052; G1/G2/G4/G5 remain open. A test-only bounded
single-identity registry verifies signed sequential link/revoke operations,
rejects replay and unauthorized signers, and checks Space publisher eligibility
against an activated registry head. A registry change blocks the old head;
revoking the Space administrator blocks publication without implicit succession.
The fixture exercises replacement epoch rejection and retains actual pending
revisions. The activation head is supplied by the caller: it is not a durable
verified epoch commitment. No recipient distribution, possession proof for
links, registry persistence, identity admin transfer, fork reconciliation,
atomic activation or production sender is implemented. No dependencies changed.
Cargo unavailable; native/WASM/fmt/Clippy qualification pending.

### Batch 12 — policy approval and persistent registry candidate

ADR-053 records five approved product policies; docs/14-security-contract-proposal.md
proposes G1/G2/G4/G5 contracts and exit evidence. Existing test-only registry
now persists signed operations and reconstructs from caller-trusted genesis after
orderly reopen; rejects reordered history and substituted genesis, checks revoked
admin and explicit blocked authority, retains pending edits. No production path,
new dependencies, atomic activation, bounded JSON decoder or rollback protection.
Native/WASM qualification pending; Cargo unavailable in authoring environment.

### Batch 13 — local Notes manual-testing build

P2.1–P2.2/P3.3, FR-09/13/23, ADR-051/052/053, C60/C62/C63, G0/G2/G5.
The Flutter example can retry opening after the writer is released, without a
page reload. On Linux, an orderly shutdown explicitly unlocks the file before
closing it, including when a concurrently spawned child briefly inherits its
file description. The controlled epoch fixture verifies a staged key before it
commits the public activation and outbox together. It checks rollback, orderly
reopen and missing-key behavior while preserving pending local work. No
dependency versions, public API signatures or persisted Notes formats changed.

| Check | Executed evidence |
| --- | --- |
| Native Rust | `ci/test-native-stability.sh` on x86_64 Linux with Rust 1.94.0. All 28 core tests passed in each of 10 four-thread workspace runs after the writer fix. The pre-fix run recorded one intermittent `Busy` on reopen. |
| Rust formatting and lint | `cargo fmt --all -- --check` and `cargo clippy --locked --workspace --all-targets -- -D warnings` passed. |
| WASM engine | Locked builds for `veispace_wasm` and `veispace_flutter` passed. `ci/test-authority-browser.sh` passed all 19 tests with Chrome headless shell 151.0.7922.34. |
| Flutter / Dart | Flutter 3.35.7 and Dart 3.9.2. Dart analysis passed and the generated native bridge returned the core version. The Flutter Web build and `ci/browser_smoke.py` passed, including writer retry and injected IndexedDB request/quota failures. |
| Packaged Web build | Served the extracted ZIP with its included launcher. Offline multiline Unicode save, oversized-draft rejection and saved-revision restore passed in Chrome headless shell. |

Linux desktop UI, the native production keyring, mobile targets, Safari,
Firefox, and Swift/Kotlin runtime bindings were outside this qualification.
The [manual testing guide](15-manual-testing.md) scopes this handoff to local
Notes in Chromium. G0/G1/G2/G4/G5 remain open for their outstanding evidence.
The next security fixture should bind the activated epoch to verified registry
heads and recipients. Shared testing also depends on the reviewed protocol,
discovery and replication gates.

### Batch 14 — registry-bound activation fixture and Flutter acceptance

P3.3/P5.1, FR-06/14/16/17, ADR-051/052/053, G1/G2/G5. The fixture derives
the eligible device list from signed registry replay and tests scoped
activation evidence against that list. Tests reject a changed roster, a
rebound old signature, the wrong key or Space, and a revoked or unauthorized
administrator. After reopen, the latest verified registry still blocks
activation while pending Notes edits remain recoverable. The security
proposal documents the fixture's boundaries. The Flutter acceptance matrix
defines mobile and Web sign-off for the full sharing app.

On x86_64 Linux with Rust 1.94.0, formatting and workspace Clippy passed,
and `cargo test --locked --workspace -- --test-threads=4` passed 28 core
tests. `ci/test-authority-browser.sh` passed 19 tests in Chrome headless
shell 151.0.7922.34. This increment changes test code and documentation.
Browser and mobile app releases, production key storage, and live exchange
were outside this run. The next controlled vertical slice needs a Space roster
derived from grants and verified registry heads, recipient-bound envelopes,
and a verified persist-before-ACK exchange between independent replicas.

### Batch 15 — first encrypted snapshot delivery

P3/P4 candidate, ADR-051/052/053, G1/G2/G3/G5. The controlled exchange
covers one sender restart, delivery into an empty receiver, transactional
snapshot and receipt persistence, receiver restart and zero dispatch after
learned publisher revocation. See the Flutter sharing acceptance matrix for
scope and remaining work. Native workspace tests passed with 29 core tests.
Chromium reported 20 passing WASM tests. The browser runner now parses the
positive pass count so that counts ending in zero are accepted. Rust formatting
and workspace Clippy with warnings denied passed.

### Batch 17 — local DHT delivery semantics

The Veilid 0.5.7 capability test now creates a single-subkey record,
writes a synthetic value with connectivity disabled, reads the local
value back and inspects the record. The write returns success and the
inspection still lists subkey zero as queued offline. A Flutter delivery
indicator must wait for the intended receiver's authenticated persistence
receipt. This capability probe uses an isolated native store.

The live sharing path depends on the G1 review of the signed wire format
and key envelopes. G3 requires independent network replicas to demonstrate
record discovery and delivery, and the mobile acceptance matrix requires
Android and iOS builds.
