# VeiSpace sharing preview

This is an experimental browser front end for the two-process synthetic exchange (P4/P5, ADR-049). Use the Mac project where VeiSpace-pair.sh succeeded. Leave the existing target directory in place. Put this unzipped folder inside VeiSpace, open Terminal in VeiSpace and run

    bash VeiSpace-Preview/start.sh

The launcher uses rustc and libraries from the earlier standard TCP build. Python 3 serves the bundled Flutter Web app on loopback. Keep Terminal open. The browser link is private to the session. Use Ctrl+C to stop the server. No Flutter SDK is needed to run it.

1. Choose a sample and select Invite Bob. Expect a verified reader invitation after both peers attach.
2. Select Decline. The preview cancels both local processes before sending a note. This does not publish a signed rejection.
3. Select New exchange and choose a different sample. Invite Bob and select Accept. The displayed note on Bob's side must match Alice's selection. Delivery verified requires the signed receipt for the exact snapshot and successful exit of both peers.
4. Repeat with a narrow browser window. Use Cancel exchange if a peer stalls. A new exchange generates fresh keys.

By default, the two temporary Rust processes use live Veilid DHT records. A Python supervisor exchanges temporary contact cards locally, passes user decisions to the receiver and displays status. Only a fixed sample index is reported back after Rust verifies and restores the Loro snapshot. The web app never reads personal notes. Local sessions are disposable. DHT records may remain on the network after exit. Only use synthetic data.

For a separate offline UI test, append --offline. That mode uses local Veilid storage and file-based test fixtures between peers. It is labelled simulated delivery and cannot qualify live networking.

This preview uses a local native helper on one Mac. It does not implement mobile or standalone browser Veilid, persistent credentials, production authorization, general editing or interoperability. G1–G7 remain open. No production signed wire has been approved. The Flutter source is in lib, the native test in peer.rs and the local coordinator in preview.py. Rebuild the UI using Flutter 3.35.7 with flutter pub get followed by flutter build web --no-web-resources-cdn --pwa-strategy=none.
