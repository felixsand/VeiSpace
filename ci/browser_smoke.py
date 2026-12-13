"""Drive the generated bridge and Flutter editor across browser restarts."""
import functools
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
import os
from pathlib import Path
import tempfile
import threading

from playwright.sync_api import expect, sync_playwright


class Site(SimpleHTTPRequestHandler):
    def end_headers(self):
        self.send_header("Cross-Origin-Opener-Policy", "same-origin")
        self.send_header("Cross-Origin-Embedder-Policy", "require-corp")
        super().end_headers()


def check_editor(page, phase):
    page.locator("flt-semantics-placeholder").dispatch_event("click")
    textbox = page.get_by_role("textbox")
    if phase == "write":
        page.get_by_role("button", name="Create document").click()
        textbox.click()
        page.keyboard.type("Saved through Flutter")
        page.get_by_role("button", name="Save", exact=True).click()
        expect(page.get_by_text("Saved locally", exact=True)).to_be_visible()
    else:
        check_restored_note(page)


def check_restored_note(page):
    expect(page.get_by_text("Document restored", exact=True)).to_be_visible()
    page.get_by_role("textbox").click()
    expect(page.locator(":focus")).to_have_value("Saved through Flutter")


def check_rejected_save(page, quota):
    page.evaluate("""quota => {
        const original = IDBObjectStore.prototype.put;
        IDBObjectStore.prototype.put = function(value, key) {
            if (this.name !== "col1") return original.call(this, value, key);
            IDBObjectStore.prototype.put = original;
            const db = this.transaction.db;
            const previous = this.get(key);
            // Read the pending value before the duplicate-key request rejects.
            previous.onsuccess = () => {
                const before = new Uint8Array(previous.result);
                this.transaction.addEventListener("abort", () => {
                    const stored = db.transaction("col1").objectStore("col1").get(key);
                    stored.onsuccess = () => {
                        const after = new Uint8Array(stored.result);
                        window.pendingPreserved = before.length > 0 &&
                            before.length === after.length &&
                            before.every((byte, i) => byte === after[i]);
                    };
                });
            };
            if (quota) {
                this.transaction.addEventListener("abort", () => { window.quotaAborted = true; });
                throw new DOMException("Injected quota failure", "QuotaExceededError");
            }
            return this.add(value, key); // Duplicate key aborts the real transaction.
        };
    }""", quota)
    page.get_by_role("textbox").click()
    page.keyboard.press("End")
    page.keyboard.type(" unsaved")
    page.get_by_role("button", name="Save", exact=True).click()
    expect(page.get_by_text("Write failed. Your draft is still here.", exact=True)).to_be_visible()
    if quota:
        page.wait_for_function("window.quotaAborted === true")
    else:
        page.wait_for_function("window.pendingPreserved === true")
    page.get_by_role("textbox").click()
    expect(page.locator(":focus")).to_have_value("Saved through Flutter unsaved")


def check_restart(chromium, root, entry):
    handler = functools.partial(Site, directory=root)
    with ThreadingHTTPServer(("127.0.0.1", 0), handler) as server:
        threading.Thread(target=server.serve_forever, daemon=True).start()
        try:
            with tempfile.TemporaryDirectory() as profile:
                for phase in ("write", "read"):
                    context = chromium.launch_persistent_context(
                        profile, executable_path=os.environ.get("CHROME_BIN"),
                        args=["--enable-unsafe-swiftshader"],
                    )
                    try:
                        page = context.pages[0]
                        page.goto(f"http://127.0.0.1:{server.server_port}/{entry}?phase={phase}")
                        if entry == "smoke.html":
                            page.wait_for_function("window.smokeResult")
                            assert page.evaluate("window.smokeResult") == "passed"
                        else:
                            check_editor(page, phase)
                            if phase == "write":
                                check_rejected_save(page, quota=False)
                                contender = context.new_page()
                                contender.goto(page.url)
                                contender.locator("flt-semantics-placeholder").dispatch_event("click")
                                expect(contender.get_by_text("This note is open in another session.", exact=False)).to_be_visible()
                                page.close()
                                contender.get_by_role("button", name="Try again").click()
                                check_restored_note(contender)
                                check_rejected_save(contender, quota=True)
                        print(f"{root} {phase} passed", flush=True)
                    finally:
                        context.close()
        finally:
            server.shutdown()


if __name__ == "__main__":
    with sync_playwright() as browser:
        check_restart(browser.chromium, Path("target/browser-smoke"), "smoke.html")
        check_restart(browser.chromium, Path("examples/flutter_notes/build/web"), "")
