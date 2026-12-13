"""Run a wasm-bindgen browser test executable using Playwright Chromium."""
import os
import re
import subprocess
import sys
import tempfile
import time

from playwright.sync_api import sync_playwright


def main():
    env = {**os.environ, "NO_HEADLESS": "1", "WASM_BINDGEN_TEST_ADDRESS": "127.0.0.1:0"}
    with tempfile.TemporaryFile(mode="w+b") as log:
        runner = subprocess.Popen(
            ["wasm-bindgen-test-runner", *sys.argv[1:]], env=env, stdout=log,
            stderr=subprocess.STDOUT,
        )
        try:
            deadline = time.monotonic() + 120
            while time.monotonic() < deadline:
                output = os.pread(log.fileno(), 65536, 0).decode(errors="replace")
                found = re.search(r"available at (http://127\.0\.0\.1:\d+)", output)
                if found:
                    break
                if runner.poll() is not None:
                    raise RuntimeError(output)
                time.sleep(0.1)
            else:
                raise TimeoutError(output)
            with sync_playwright() as playwright:
                browser = playwright.chromium.launch(executable_path=os.environ.get("CHROME_BIN"))
                try:
                    page = browser.new_page()
                    page.on("pageerror", lambda error: print(error, file=sys.stderr))
                    page.goto(found.group(1), wait_until="domcontentloaded")
                    page.wait_for_function(
                        "document.querySelector('#output')?.textContent.includes('test result: ')",
                        timeout=90000,
                    )
                    results = page.locator("#output").text_content()
                    print(results)
                    if not re.search(r"^test result: ok\. [1-9][0-9]* passed; 0 failed;", results, re.MULTILINE):
                        raise RuntimeError("Browser fixture failed or no browser tests ran")
                finally:
                    browser.close()
        finally:
            if runner.poll() is None:
                runner.terminate()
                runner.wait(timeout=10)


if __name__ == "__main__":
    main()
