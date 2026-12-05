#!/bin/sh
set -eu

if command -v apt-get >/dev/null 2>&1; then
    export DEBIAN_FRONTEND=noninteractive
    apt-get update
    apt-get install -y --no-install-recommends ca-certificates build-essential python3
elif command -v dnf >/dev/null 2>&1; then
    dnf install -y ca-certificates gcc gcc-c++ make python3
else
    echo "Unsupported CI container: no apt-get or dnf found." >&2
    exit 1
fi

# The pinned toolchain is installed by the host workflow and mounted into this container.
python3 - <<'PY'
import json
import subprocess

metadata = json.loads(subprocess.check_output(
    ["cargo", "metadata", "--format-version", "1"],
    text=True,
))
packages = {
    package["name"]: {dependency["name"] for dependency in package["dependencies"]}
    for package in metadata["packages"]
    if package["name"].startswith("ktile-")
}
expected = {
    "ktile-model": set(),
    "ktile-layouts": {"ktile-model"},
    "ktile-core": {"ktile-model", "ktile-layouts"},
}
if packages != expected:
    raise SystemExit(
        "Unexpected Ktile crate dependency graph: "
        f"expected {expected!r}, got {packages!r}"
    )
print("Ktile crate dependency boundaries: PASS")
PY

cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --all-targets
cargo test --workspace --doc
cargo test --workspace --release --all-targets
cargo test --workspace --release --doc
cargo build --workspace
cargo build --workspace --release
