# Flutter sharing app acceptance

The sign-off build is an installable Flutter app on Android and iOS and a
Flutter Web app. It exercises VeiSpace through its generated Dart bindings and
the shared Rust core. Use the same Notes profile on all three platforms. The
test operator needs two identities and at least three device instances so
membership changes, device linking and device revocation can be exercised
independently. Use a separate browser profile per Web device. Verify Android
to Web and iOS to Web in both directions.

The Batch 13 Notes build has passed user testing for local save, restore and
writer handover. The sharing rows below describe acceptance criteria for later
builds. Record the platform, OS or browser version, build ID, participant and
device setup, expected result and actual result for each row.

| App journey | How to test | Pass condition | Work dependency |
| --- | --- | --- | --- |
| Identity and onboarding | Create separate identities on mobile and Web. Close the app and reopen it. | Identities and device credentials persist on supported platforms. Routine use requires no recovery phrase. Browser storage limitations are visible. | P3, G0/G1 |
| Spaces and documents | Create and rename a Space. Create, edit, list and delete Notes while offline. Reopen on the same device. | Local state, references and pending changes survive restart. Deletions do not reappear after reconnect. | P2/P4, G5 |
| Contact cards and invites | Exchange contact cards. Send a targeted invite and accept it later. Repeat with a generic link and explicit admin approval. Try a cancelled, expired or reused invite. | Admission is limited to eligible recipients. Generic requests remain pending until approved. Rejected invites do not unlock data. | P5, G2/G3/G4 |
| Shared editing | Edit one shared note on mobile and Web before reconnecting either. Bring devices online sequentially. Pause and resume sync. | Both devices converge and retain full local replicas. The app distinguishes pending, blocked and verified sync states. | P4/P5, G1/G2/G3/G5 |
| Attachments | Add a file while offline. Sync across platforms, open it and compare bytes. Interrupt and resume transfer, then delete it. Try a file over 5 MiB. | Original bytes match, deleted files remain deleted, and the over-limit file produces a clear error without partial publication. | P2/P4, G3/G5 |
| Roles and administration | Invite a Read member. Attempt to edit, upgrade to ReadWrite, then transfer administration and ownership to eligible successors. | Read cannot publish edits. Only the designated admin can change membership. The former Owner becomes ReadWrite after transfer. | P5, G2 |
| Revocation and conflict | Make edits on a device while offline. Revoke that device or its membership. Reconnect after the revocation is learned. Exercise a controlled authority fork. | Revoked devices receive no replacement keys and submit no newly unauthorized content once revocation is known. Local pending edits remain accessible. A fork blocks publication and permits local edits. | P4/P5, G2/G5 |
| Device linking and Private User Space | Link a second device under one identity. Sync contacts, membership references and full live Space data. Revoke one device. | A linked device inherits eligible content access. Admin designation requires explicit transfer. Revocation targets the selected device. | P6, G2/G3/G4 |
| Backup and recovery | Export an archive, restore with the phrase on a fresh instance, and test the phrase with no archive or surviving replica. Exercise emergency takeover and a supported root migration. | The archive warns about plaintext and contains no reusable device credentials. Phrase-only recovery restores identity. Eligible data returns when available, with freshness reported. Transferred ownership stays transferred. | P7, G2/G3/G4/G5 |
| Reconciliation and storage | Rejoin a stale replica after the checkpoint horizon with unsent work. Inspect sync status and local diagnostics after recovery. | Live data converges, pending edits remain recoverable, stale data does not reappear, and diagnostics expose no content or credentials. | P4/P8, G2/G3/G5 |

## Implementation order

1. Qualify the exact identity, Space authority and epoch activation contracts.
   Batch 14 exercises a signed activation against replayed registry evidence
   in a controlled fixture. The remaining integration must bind all relevant
   registry heads and Space grants and validate device possession and envelopes.
2. Run a controlled two-device exchange with encrypted objects and durable
   acknowledgements. Verify restart, offline merge, revocation, key rotation
   and local recovery of blocked edits before enabling a sharing UI.
3. Expose identity, Spaces, invitations, membership and sync through the Dart
   bridge, then exercise the first mobile/Web pair through the Flutter app.
   Extend the same app to the rest of the table as the core gates are met.
4. Run the complete matrix on installable mobile builds and a browser-hosted
   build for product sign-off. Production publication also requires the
   protocol compatibility and release gates G6/G7.

See [implementation phases](07-implementation.md), [open gates](09-open-issues.md)
and [conformance scenarios](../tests/conformance-cases.md).

## Batch 15 controlled exchange

The engine fixture opens two persistent namespaces. A sender saves an offline
edit, restarts, and seals the recovered Loro snapshot for a registered device.
The receiver verifies and opens that record, commits the snapshot and receipt
together, and reads both after restart. A signed publisher revocation blocks
the next dispatch and leaves its pending edit recoverable. This exercises
first delivery into an empty replica with an in-process mailbox and a
pre-provisioned key. Recipient key provisioning, live Veilid transport,
authenticated acknowledgements, concurrent merge, and the Flutter sharing
screens still require implementation and qualification.

## Batch 16 recipient delivery and acknowledgement

The exchange fixture wraps the epoch key for the receiver's distinct DH
credential. The signed envelope binds both device and DH keys, the Space
authority and the activation proof. A different DH secret fails to decrypt it.

After reopening, the receiver checks the stored snapshot against its receipt
and signs an acknowledgement. The sender checks the recipient signature
against the expected activation, delivery and snapshot.

The fixture supplies trusted credential associations and retains credentials
in memory across reopen. Production invitations must establish those
associations through verified possession and membership evidence. Live
Veilid delivery and the Flutter sharing flow remain open.

## Batch 19 invitation proof fixture

The controlled exchange now checks a signed, targeted offer and an acceptance
that proves knowledge of a challenge encrypted for the recipient's DH key.
The fixture uses an injected time to test expiry and checks the wrong signer,
wrong challenge and duplicate registry link. Successful admission precedes
epoch activation and note delivery in the fixture.

The fixture uses one identity registry and holds the invitation in memory.
Two independently enrolled identities, durable invite consumption, discovery
and network delivery still need implementation. Live sharing also depends on
review of the registered invitation and envelope transcripts.

## Batch 20 persisted invitation fixture and network probe

The sender stages invitation and acceptance digests, the resulting registry
head, and the signed registry history together. A rollback leaves both
records absent. After commit and reopen, the sender replays the registry
before it releases the test epoch. The matching acceptance resolves to the
stored head and a conflicting acceptance fails. The fixture still holds
device credentials in memory and uses one identity registry.

The independent native DHT capability test exchanges a random synthetic
value with a second Veilid engine and distinct storage. It requires live
bootstrap connectivity and checks that the write is absent from the offline
queue and that the second engine can refresh the exact value. Run it with
`cargo test --locked --workspace veilid_live_delivery -- --ignored --nocapture`.
It exercises transport capability without using invitation data or note content.

In the managed execution workspace, the live probe timed out before both
peers reported public routing readiness. No DHT value was exchanged.
The controlled tests passed on native Linux (29) and Chromium WASM (20).

## Batch 21 live-probe diagnostics

The original probe compiled on macOS and timed out before it reported both
peers ready. The updated probe gives bootstrap 120 seconds and starts a
separate 30-second DHT deadline after both peers become ready. It reports
each peer's attachment state, live and reliable peer counts, and public
routing readiness. The diagnostic lines omit addresses and node identifiers.

## Batch 22 bootstrap logging

On macOS, both engines started and stayed in Attaching with zero live
peers. The bootstrap TXT query returned records and both advertised
TCP endpoints accepted connections. To capture Veilid's bootstrap
processing, run the probe with `VEISPACE_BOOTSTRAP_DEBUG=1`. The output
can include bootstrap records and endpoint details. The diagnostic
leaves the pinned version and bootstrap signing keys in place.

## Batch 23 direct bootstrap diagnostic

The macOS trace showed Veilid's internal TXT resolver timing out before
a bootstrap peer was selected. A standalone TXT query and TCP connections
to both advertised endpoints succeeded. The native probe now has an
opt-in direct mode that uses those endpoints over WebSocket and retains
Veilid's default bootstrap signing keys and signed v1 response validation.
Run with `VEISPACE_DIRECT_BOOTSTRAP=1 VEISPACE_BOOTSTRAP_DEBUG=1`.
This mode bypasses TXT lookup for bootstrap discovery. Hostname resolution
and signed-response validation still apply.

## Batch 24 direct native TCP bootstrap probe

On macOS, the direct WebSocket probe resolved both advertised endpoints,
then Veilid reported connection failure before discovering peers. The
probe now accepts `VEISPACE_DIRECT_BOOTSTRAP=tcp` to try the advertised
native Veilid TCP transport with the same signed v1 bootstrap validation.
Use `ws` for the previous WebSocket probe, or leave the variable unset
for normal TXT bootstrap.

## Transport review, 2026-12-13 (ADR-049, P4/P5, G1–G5 open)

Suspend operator bootstrap trials. The Mac trace shows 284 connect failures
with zero live peers across two nodes. TCP mode resolved both hosts. In
veilid-core 0.5.7 network_manager/network/native/mod.rs, the TCP branch of
send_recv_data_unbound_to_dial_info wraps the connect call before sending
the B01T request. The error display loses the inner cause. A successful nc
connection cannot establish that the Veilid process connected. Neither a
firewall nor a server outage is established. The captured signed v1 TXT
records verify with the default signing keys. No alternate keys or unsigned
bootstrap fallback are used.

The manual hosted workflow runs controlled tests on macOS and Linux, then
the ignored synthetic delivery test. TCP preflight uses the pinned socket
helper with a 10 s total budget before starting nodes. A successful connect
does not qualify bootstrap. Require public routing readiness, a non-offline
write and matching forced read from the other node. This still tests only
32 random bytes. Preserve failing results and do not request user retries.

The detached exchange fixture stages the signed encrypted Loro record in
a real single-writer DHT record, closes and reopens it, requires offline
status and checks byte equality before decoding. The receiver still obtains
the bytes through the test harness. No exchange fixture data goes online.
Next require independently running peers, reviewed invitation and envelope
formats, recipient persistence through restart and a verified receipt before
Flutter sign-off. No production networking or SDK behavior changed.

## Isolated standard TCP experiment (ADR-049, P4, G1–G5 remain open)

On macOS both endpoints accepted Rust std::net::TcpStream::connect_timeout.
The native Veilid connector had reported OS code 9 for both. Different
executables were tested, so this does not isolate a defect to a dependency.

Run python3 ci/try-standard-tcp.py for loopback only. With --live the same
build additionally runs the existing synthetic two-node DHT probe. This
requires Python 3, Cargo, cached dependencies or registry access and an
unrestricted network for public delivery. No Flutter launch is involved.
The script verifies the locked upstream crate digest and works in a temporary
workspace under target. It patches only the native Tokio unbound connector,
using a bounded standard Rust connection on a blocking worker, restoring
nonblocking mode and TCP_NODELAY before registering with Tokio. No zero-linger
option is applied to these sockets. Bound connections retain upstream behavior.
Timeout cancels the caller's wait. A running blocking connect may continue
until its own timeout. Do not ship this experiment as a general network fix.
No trust keys, DHT semantics, security gates or production SDK defaults change.

Require both loopback tests before the public probe. A successful preflight
only proves TCP connectivity. Require both nodes ready and verified retrieval
of a synthetic DHT value for live delivery. Zero live peers or queued writes
remain failures. Never send real documents or secrets in this probe.
