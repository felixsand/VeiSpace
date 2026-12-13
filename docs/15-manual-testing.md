# VeiSpace Notes manual testing

Use a fresh browser profile with synthetic notes. This pass covers the
local-only Flutter Notes slice under ADR-051 and ADR-052 (P2.1–P2.2, FR-09,
FR-13, FR-23, G0 and G5). Shared Spaces, invites, device linking, publication,
replication and identity recovery are outside this pass. Browser site-data
clearing or eviction can remove the local copy.

## Browser setup

If you have the prebuilt Web bundle, extract it and run:

```sh
python3 serve-notes.py --directory web
```

For a source build, install the pinned Rust toolchain via rustup, Flutter 3.35.7
and Python 3. From the repository root:

```sh
(cd bindings/dart && dart pub get --enforce-lockfile)
(cd examples/flutter_notes && flutter pub get --enforce-lockfile)
cargo install wasm-bindgen-cli --version 0.2.130 --locked
ci/web.sh
(cd examples/flutter_notes && flutter build web --no-pub --no-web-resources-cdn)
python3 ci/serve-notes.py
```

Open http://127.0.0.1:8765/ in Chromium. Keep the same host, port and browser
profile throughout. The helper serves locally and supplies the isolation
headers needed by the Flutter Web bridge. For Linux desktop setup, use the
[foundation build instructions](12-foundation.md#build-and-run). Desktop
qualification requires a working Secret Service keyring.

## Acceptance checks

| Scenario | Action | Expected result |
| --- | --- | --- |
| First save | Select **Create document**, enter `VeiSpace 🌲 åäö` on the first line and a second line of text, then select **Save**. | The editor displays **Saved locally** and keeps both lines. |
| Restart | Close the browser entirely. Reopen the same URL with the same profile. | **Document restored** appears and the saved text matches exactly. |
| Offline save | After the app loads, disable network access in DevTools. Edit the note and select **Save**. Re-enable network access to reload the localhost page. | The save succeeds while offline, and reopening restores the changed text. |
| Second writer | With the first tab open, open the same URL in a second tab. Close the first tab and select **Try again** in the second. | The second tab offers no save action while the first owns the note. It restores the saved note after retry. |
| Rejected save | In the active tab, replace the text with more than 256 KiB of ASCII and select **Save**. Check the draft, then reload. | **Write failed. Your draft is still here.** appears. The oversized draft remains in the editor until reload, which restores the last successful save. |

Record browser version, OS, scenario, expected and actual results, and steps to
reproduce any failure. A separate automated browser test injects IndexedDB
transaction failures, including a quota exception. The manual size-limit check
exercises a local admission limit (C63).
