#!/usr/bin/env bash
set -euo pipefail

if ! command -v cargo-audit >/dev/null 2>&1 && ! cargo audit --version >/dev/null 2>&1; then
  echo "cargo-audit is required. Install it with: cargo install cargo-audit --locked" >&2
  exit 1
fi

# Versions 3.0.1 and 3.0.2 may use the upstream correction for the already
# published zbus 5.19.1 fix while RustSec/advisory-db#3841 is pending.
# All other versions and findings use the standard database.
case "$(awk -F '"' '/^version = / { print $2; exit }' Cargo.toml)" in
  3.0.1|3.0.2) ;;
  *) exec cargo audit ;;
esac

audit_dir="$(mktemp -d)"
trap 'rm -rf -- "$audit_dir"' EXIT
if cargo audit --json > "$audit_dir/official.json"; then
  cat "$audit_dir/official.json"
  exit 0
fi
cat "$audit_dir/official.json"

# Continue only when the official audit found exactly this one version.
python3 - "$audit_dir/official.json" <<'PY'
import json
import sys
from pathlib import Path

report = json.loads(Path(sys.argv[1]).read_text())
findings = report["vulnerabilities"]["list"]
if len(findings) != 1 or report["vulnerabilities"]["count"] != 1:
    sys.exit("The audit found unexpected vulnerabilities.")
finding = findings[0]
if (finding["advisory"]["id"], finding["package"]["name"], finding["package"]["version"]) != (
    "RUSTSEC-2026-0724", "zbus", "5.19.1"
):
    sys.exit("The audit finding is outside the approved zbus 5.19.1 correction.")
PY

git clone --quiet --depth 1 https://github.com/RustSec/advisory-db.git "$audit_dir/db"
python3 - "$audit_dir/db/crates/zbus/RUSTSEC-2026-0724.md" <<'PY'
import sys
from pathlib import Path

path = Path(sys.argv[1])
original = path.read_text(encoding="utf-8")
old = '[versions]\npatched = [">= 6.9.0"]\n'
if original.count(old) != 1:
    sys.exit("The official advisory changed. Re-run the standard audit.")
# Correct only the exact approved version. All other advisories and versions
# stay subject to the original ranges and normal audit policy.
corrected = '[versions]\npatched = ["= 5.19.1", ">= 6.9.0"]\n'
path.write_text(original.replace(old, corrected), encoding="utf-8")
PY

echo "Rechecking all dependencies with the approved correction for zbus 5.19.1."
cargo audit --db "$audit_dir/db" --no-fetch
