# Arithmetic Evaluator

Run CLI:
```
cargo run -- "1+1"
```

## Build

Build workspace:
```
cargo build --release
```

Build WASM:
```
cd wasm && wasm-pack build --target nodejs
```

Build Python bindings:
```
cd pyo3-bindings && uv run maturin develop
```

Build C bindings:
```
cd c-bindings && make build
```

## Test

Test all:
```
./test-all.sh
```

Test Rust:
```
cargo test
```

Test WASM:
```
node --test wasm/test.mjs
```

Test Python:
```
cd pyo3-bindings && uv run pytest test_arithmetic.py -v
```

Test C:
```
cd c-bindings && make test
```
