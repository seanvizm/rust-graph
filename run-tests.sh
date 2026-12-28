#!/usr/bin/env bash

set -euo pipefail

script_dir="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
cd "$script_dir"

if ! command -v cargo >/dev/null 2>&1; then
    echo "cargo is required to run the Rust test suite." >&2
    exit 1
fi

echo "Running all Rust unit and integration test targets..."
cargo test --all-targets
