#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
ci/web.sh
mkdir -p target/browser-smoke
cp -R examples/flutter_notes/web/pkg target/browser-smoke/
(cd examples/flutter_notes && dart compile js tool/browser_smoke.dart -o ../../target/browser-smoke/smoke.js)
cat > target/browser-smoke/smoke.html <<'HTML'
<!doctype html><meta charset="utf-8"><script>
window.reportSmoke = value => { window.smokeResult = value; };
window.addEventListener('error', () => window.reportSmoke('script error'));
</script><script defer src="smoke.js"></script>
HTML
(cd examples/flutter_notes && flutter build web --no-pub --no-web-resources-cdn)
python3 ci/browser_smoke.py
ci/test-authority-browser.sh
