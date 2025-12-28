#!/usr/bin/env bash
set -e

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$ROOT_DIR"

echo "=== Building and testing all targets ==="
echo

echo ">>> Rust: cargo test"
cargo test
echo

echo ">>> Rust: cargo build --release"
cargo build --release
echo

echo ">>> CLI: test run"
cargo run -p cli -- "1+1"
echo

echo ">>> WASM: build"
cd "$ROOT_DIR/wasm"
wasm-pack build --target nodejs
echo

echo ">>> WASM: test"
node --test test.mjs
echo

echo ">>> Python: build"
cd "$ROOT_DIR/pyo3-bindings"
uv run maturin develop
echo

echo ">>> Python: test"
uv run pytest test_arithmetic.py -v
echo

echo ">>> C: build and test"
cd "$ROOT_DIR/c-bindings"
make test
echo

cd "$ROOT_DIR"
echo "=== All tests passed! ==="
