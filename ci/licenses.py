"""Produce a lockfile-based inventory, including host and target dependencies."""
import csv
import json
from pathlib import Path
import subprocess
import sys

packages = json.loads(subprocess.check_output(
    ["cargo", "metadata", "--locked", "--format-version", "1", "--all-features"]
))["packages"]
out = csv.writer(sys.stdout)
out.writerow(("name", "version", "declared_license", "license_file"))
for p in sorted(packages, key=lambda x: (x["name"], x["version"])):
    if p["source"] or Path(p["manifest_path"]).is_relative_to(Path("vendor").resolve()):
        out.writerow((p["name"], p["version"], p["license"], p["license_file"]))
