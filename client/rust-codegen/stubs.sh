#!/usr/bin/env bash
# Build the Python client into its venv and write the stubs of `armada_client._core` from the
# built extension module, with PyO3's introspection. Needs crates/armada-python/.venv with
# maturin and ruff (`python3.12 -m venv .venv && .venv/bin/pip install maturin ruff pytest`).
set -euo pipefail
cd "$(dirname "$0")/crates/armada-python"

venv="$PWD/.venv"
export VIRTUAL_ENV="$venv"
"$venv/bin/maturin" develop --quiet

out="$PWD/target/stubs"
rm -rf "$out"
"$venv/bin/maturin" generate-stubs --quiet --out "$out"
rm -rf python/armada_client/_core
cp -R "$out/armada_client/_core" python/armada_client/_core
"$venv/bin/ruff" format --quiet python/armada_client/_core
