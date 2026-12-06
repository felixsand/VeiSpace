# VeiSpace — SDK and public API specification

Status: proposed interface contract implementing approved requirements. Names, language signatures and distribution package IDs are illustrative until API v1. One Rust core, no alternate security/replication implementation for bindings.

Flutter native and web are the first feature-complete SDKs. Rust is the shared implementation; maintain Swift/Kotlin/TypeScript build and interoperability compatibility from foundation, with full wrappers delivered later. The library brand is VeiSpace across all SDKs. Candidate distribution names use the `veispace` stem (Rust, Flutter and npm) and `VeiSpace` (Swift); exact package coordinates and registry availability are not yet confirmed. Existing illustrative API type names remain provisional.

## 1. Target matrix

| SDK | Targets | Proposed binding | Packaging candidate |
|---|---|---|---|
| Rust | Linux, Windows, macOS, iOS/Android Rust consumers, browser WASM | Direct crate | crates.io |
| Swift | iOS/iPadOS/macOS | UniFFI | Swift Package / XCFramework |
| Kotlin | Android, supported JVM desktops if validated | UniFFI | Maven/AAR + target native binaries |
| TypeScript | Browser; other JS environments only where Veilid/runtime supported | wasm-bindgen + idiomatic TS wrapper | npm |
| Dart / Flutter | Android, iOS, Windows, macOS, Linux | Flutter Rust Bridge native FFI (preferred; validate) | pub.dev Flutter package + native libraries |
| Dart / Flutter Web | Browser, JS-compiled Flutter and compatible Dart WASM builds | Flutter Rust Bridge web (preferred); thin Dart JS interop fallback to same Rust WASM core if necessary | Same Flutter package via conditional platform implementation |

Browser support is mandatory from foundation, not a later port. Flutter native/web is first-class, including API parity, CI, packaging and reference example. Validate FRB version and browser features, generated types, streaming, cancellation and async calls on actual targets; Flutter's Dart WASM output and Rust WASM module are separate concerns. Flutter JS fallback is acceptable only if it still uses the same Rust WASM core and meets the security/feature contract. Avoid claiming all platforms work before testing. Kotlin JVM desktop and non-browser JS runtime are conditional targets, not promises. Pin toolchains and publish exact supported version/platform matrix before release. See [R10-R13].

## 2. API conventions

Opaque typed IDs, no secret-key bytes exposed outside explicit backup/recovery. Async for storage/network/crypto or large object I/O; no blocking UI thread. Cancellation of a caller does not roll back an already committed operation; status is queryable. Byte arrays for native Loro/attachment data; streaming or bounded chunks for large objects. Use u64 values safely across bindings (TS BigInt or canonical decimal string, never lossy Number; Dart web equivalent tested). Error codes stable and structured with retryability, affected scope and safe message. Every handle tied to live engine and authorized user; validate permission at use, not merely when handle created. Subscriptions produce snapshot + revision token and subsequent notifications with coalescing; on overflow issue resync-required. No permanent event stream. No raw Veilid or mutable Loro handle outside authorized transaction.

## 3. Shared API surface (logical signatures)

| Service | Operations | Semantics |
|---|---|---|
| Engine | `open(config)`, `close()`, `connect()`, `pauseSync()`, `resumeSync()`, `syncNow(scope?)`, `status()`, `subscribe()` | One active user per installation; restore outbox; local operations work offline; lifecycle and budget updates |
| Identity | `createIdentity()`, `getIdentity()`, `recover(phrase, archive?)`, `createLinkRequest()`, `approveLink(request)`, `completeLink()`, `listDevices()`, `revokeDevice(id)`, `identityAdminStatus()`, `transferIdentityAdmin(targetDevice)` | Only designated identity admin approves/revokes/transfers; explicit root reset if lost; phrase alone cannot rediscover Spaces; fresh credentials |
| User | `getProfile()`, `updateProfile()`, `contactCard()`, `importContact(card)`, `listContacts()`, `removeContact()` | Private User Space synchronization |
| Space | `create(profileId, name, metadata)`, `get(id)`, `list(query)`, `updateMetadata()`, `leave()`, `delete()`, `status()` | Immutable profile, nonunique mutable name; leave distinct from delete; no cross-doc atomicity |
| Membership | `listMembers()`, `inviteTargeted(user, role, options)`, `createInviteLink(role, options)`, `acceptInvite()`, `listJoinRequests()`, `approveJoin()`, `revokeInvite()`, `changeRole()`, `removeMember()`, `rotateKeys()`, `upgradeProtocol()` | Designated administrative device, online precondition and proof checks; returns pending/applied/rekey status; no promise of instantaneous network effect |
| Administration | `getAdminStatus()`, `transferAdminDevice(targetDevice)`, `transferOwnership(targetUser, targetDevice)`, `recoverAdmin(recoveryInput)` | Proposed async APIs; distinct Owner/admin capability, pending transfer/rekey/conflict, validated root recovery; no ordinary device automatically becomes admin |
| Document | `create(space, name, metadata)`, `get(ref)`, `list(space, query)`, `readState()`, `transact(operations)`, `updateMetadata()`, `delete()`, `subscribe()` | Guarded document-level commit; stable IDs; native Loro import/export internal; app owns schemas |
| Attachment | `create(space, byteSource, metadata)`, `open(ref)`, `list(space, query)`, `delete()`, `status()`, `subscribe()` | Immutable bytes, streaming upload/read; full replication; no automatic app reference tracking |
| Reference | `resolve(ref)` (SpaceRef, DocumentRef, AttachmentRef) | Available, not yet available, deleted, inaccessible/unknown; no implied access |
| Recovery | `listRecoveryCopies()`, `read/exportRecoveryCopy()`, `discardRecoveryCopy()`, `reapplyAsNewEdit()` | Preserve default; explicit discard and app-assisted reapply; no old-authority replay |
| Backup | `exportBackup(destination, options)`, `inspectBackup(source)`, `restoreBackup(source, options)` | Standard streaming unencrypted archive; explicit sensitivity warning; staged validation; separate root phrase for identity reset vs data-only import; no password or cloud-provider integration |
| Diagnostics | `getMetrics(scope)`, `getErrors()`, `exportRedactedReport()`, `setLogLevel()`, `retry(scope)` | Local only; no external endpoints |


Exact method names are proposals; ensure equivalent eventual capabilities on all SDKs; deliver complete Flutter API first. Admin commands that publish asynchronously must distinguish local validated operation from published/reconciled state. A read handle cannot mutate. Permissions on metadata, self-leave, key rotation and upgrade follow G2. Expose Owner user separately from current administrative device; do not infer administration from Owner role. App-controlled document schema versions are metadata, not core enforced read/write versions.

## 4. Document API proposal

Cross-platform value/container model should expose actual Loro supported primitives needed by applications: maps, lists, movable lists, text/rich text, trees and counters where pinned Loro API supports them; preserve unknown container data, avoid lossy JSON round trips. Provide typed container IDs/paths and transaction operation batch, e.g. set/delete map entry, list insert/delete/move, text insert/delete/format, nested container creation, tree operations. Native Rust controlled callback may use Loro adapter operations inside engine-managed transaction; no retained mutable raw handle, no direct import of unvalidated network data. Position semantics, rich-text attributes, undo availability, conflict behavior and cursor handling documented against pinned Loro. Loro frontiers internal except safe diagnostics/advanced read APIs. All operations within a document batch commit atomically locally; separate docs may sync independently.

Illustrative Rust shape (not compilable API yet):

```rust
let engine = Engine::open(config).await?;
let space = engine.spaces().create("org.example.tasks", "Project", metadata).await?;
let doc = engine.documents().create(space.id(), "Tasks", metadata).await?;
let result = doc.transact(vec![DocOp::set("title", "Planning")]).await?;
// result means locally committed, not published or replicated.
let status = doc.sync_status().await?;
```

Illustrative Flutter shape (same semantics, not generated code):

```dart
final engine = await CollaborationEngine.open(config);
final space = await engine.createSpace(profileId: 'org.example.tasks', name: 'Project');
final doc = await engine.createDocument(spaceId: space.id, name: 'Tasks');
await doc.transact([DocOp.set(key: 'title', value: 'Planning')]);
final subscription = doc.changes.listen((change) => refresh(change));
// On widget/service disposal: cancel subscription; engine lifecycle is app-owned.
await subscription.cancel();
```

Swift: async/throws, AsyncStream or equivalent cancellation-aware wrapper. Kotlin: suspend functions, Flow/state streams. TS: Promise, AsyncIterable or subscribe/unsubscribe, Uint8Array. Dart: Future, Stream, Uint8List with native FFI or FRB web implementation. No blocking UI isolate; bridge handles large attachment stream without copying unbounded data. Flutter lifecycle adapter listens to app resume/pause and supplies available connectivity/budget hints; no background delivery promise. Web handles page termination and storage quota explicitly. SDK callbacks never expose decrypted content in logs.

## 5. Config, errors and status

Proposed `EngineConfig`: namespace/storage settings, Veilid default network privacy, auto-sync enabled, application sync bounds (storage, concurrency, bandwidth where supported), app limits within protocol ceilings, diagnostic level, platform lifecycle adapter. Do not expose configurable weaker durability, custom retry framework, public alternate transport or app-schema security policy. A Space profile may set soft limits; deterministic acceptance rules must not depend on different local configs.

Stable error families: `NetworkUnavailable`, `RetryScheduled`, `PrivacyRouteUnavailable`, `MissingDependency`, `IncompleteReplica`, `StorageQuota`, `StorageCorrupt`, `PermissionDenied`, `DeviceRevoked`, `MembershipUnknown`, `RekeyPending`, `InvalidSignature`, `InvalidEncoding`, `IntegrityFailure`, `ProtocolIncompatible`, `LimitExceeded`, `RecoveryRequired`, `BackupInvalid`, `Cancelled`, `Internal`. Exact numeric codes freeze with API. Retry automatically only for transient classes; authorization/invalid data fail closed; scope and retryability exposed. Never use exception message text as protocol contract.

Status record should contain connectivity, last observation, local commit frontier, known published coverage, acknowledged device count/set, missing objects/bytes, pending uploads, rekey/compatibility flags and error details on demand. Public state is local/pending/synchronized/degraded; precise queued/published/replicated details remain available. Unknown eligible coverage cannot be reported synchronized. Attachment progress reports verified persisted bytes vs expected; no false 100% before integrity validation. Subscription initial state and revisions are atomic with registration; consumers reload on missed/coalesced events. No telemetry service.

## 6. SDK acceptance

For each target, run the same semantic scenario: create/open offline; mutate and read Loro document; subscribe; restart and recover commit; add binary attachment and compare hash; join via authorized identity; synchronize with a different SDK on public Veilid; enforce Read-only and revocation; export/restore supported backup; report degraded state on unavailable network; cancel stream safely. Validate generated bridge/build artifacts, type conversions, Unicode/64-bit values, empty/large arrays, errors, lifecycle and browser quotas. Test Flutter native and web independently at every phase that introduces shared API. Native and WASM must consume same protocol vectors. No API parity claim until matrix passes.

## Flutter-first acceptance additions

Provide distinct `isOwner`, `canAdminister`, `adminDevice`, `authorityStatus` and `rekeyStatus` (names illustrative). Surface admin unavailable, transfer pending, authority conflict, recovery required and rekey pending with actionable typed errors. Local editing remains available when admin unavailable; do not offer ordinary admin controls on a non-designated device. Backup export/import supports app-selected destinations outside Veilid; unencrypted archive requires explicit warning about plaintext and keys. No password or cloud-provider integration. Expose identity-admin designation separately from Space admin. Flutter Rust Bridge-generated bindings target the same Rust engine. Reject attachments over 5,242,880 original bytes before publication, including streamed and decompressed inputs. Expose checkpoint/pruning status and retention pressure without exposing secrets.

## Opening the same local replica

All writable entry points must enforce ADR-052 at the storage namespace boundary. An in-process mutex alone cannot arbitrate independent processes or browser tabs. Read-only handles must reject mutations. Successful local save means the document and pending intent were committed. If authorization later blocks publication, expose the reason to the application and keep the affected edits locally recoverable.
