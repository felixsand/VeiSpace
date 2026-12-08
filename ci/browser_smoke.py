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
        expect(page.get_by_text("Document restored", exact=True)).to_be_visible()
        textbox.click()
        expect(page.locator(":focus")).to_have_value("Saved through Flutter")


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
                                contender = context.new_page()
                                contender.goto(page.url)
                                contender.locator("flt-semantics-placeholder").dispatch_event("click")
                                expect(contender.get_by_text("This note is open in another session.", exact=False)).to_be_visible()
                                page.close()
                                contender.reload()
                                check_editor(contender, "read")
                        print(f"{root} {phase} passed", flush=True)
                    finally:
                        context.close()
        finally:
            server.shutdown()


if __name__ == "__main__":
    with sync_playwright() as browser:
        check_restart(browser.chromium, Path("target/browser-smoke"), "smoke.html")
        check_restart(browser.chromium, Path("examples/flutter_notes/build/web"), "")
