# VeiSpace Notes · Restart preview

Extract VeiSpace-Restart into the existing VeiSpace folder on the Mac that ran the sharing preview. Keep target/standard-tcp-build intact. Run from VeiSpace with the old launcher stopped.

    bash VeiSpace-Restart/start.sh

This prebuilt Flutter web interface uses the same local Python coordinator and native Rust build dependencies. Wait for the browser to open. Only use the private URL in the launching terminal. Ctrl+C stops the preview.

## Acceptance check

1. Choose a sample, invite Bob, accept and wait for Delivery verified. This requires a signed receipt and a fresh Rust process successfully reopening the same sample.
2. Close the tab, stop the launcher with Ctrl+C and run the same command. Before any new invitation, Bob should show Last received note. The earlier preview used disposable profiles, so no old sample is expected on the first launch.
3. Invite Bob to a different sample and decline. The last received note should stay unchanged. Choose New exchange and accept a different sample to replace it.

The profile is separate from personal notes. It retains one received snapshot and two synthetic signing identities on this Mac in ~/Library/Application Support/VeiSpace-Preview-Restart-v1/live. Test keys use Veilid's insecure file-backed test store without Keychain protection. Never share this directory. There is no account recovery or migration. The vault is detached, and network nodes use fresh temporary directories and fresh DH keys. Browser status and sample selection use loopback only. Public Veilid records may persist. Signing identities may be linkable across exchanges. Only built-in sample notes are supported.

The stored snapshot has Bob's local signature. Reopening checks this signature, imports the Loro snapshot and checks the text against the sample set. This checks local restoration, not the current state of network authority. Restart during an invitation, history, membership persistence and sender receipt recovery are outside this test. A declined invitation cancels the local exchange.

For an isolated test run append --offline. Offline mode has its own profile, local DHT queues and simulated transfer. It never establishes public network success. The previous live preview was verified on macOS. This revision was tested with the offline harness in Chromium on Linux, including decline, relaunch and replacement. Flutter 3.35.7 release web build and Dart analysis passed. No mobile build was tested. P4/P5, ADR-049. This is a candidate fixture, not a production protocol or SDK. The invitation includes a digest binding both contact cards. Both peers must use the same build.
