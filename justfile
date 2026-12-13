# CI sets this for every job. A local gate that does not deny warnings cannot reproduce a CI
# failure.
export RUSTFLAGS := "-D warnings"

default: ci

# Everything CI gates on, runnable locally.
ci: test tooling lint no-std no-floats hack examples deny msrv site-build

# Missing tools, each with the command that installs it.
doctor:
    #!/usr/bin/env bash
    missing=0
    check() { if ! eval "$2" >/dev/null 2>&1; then echo "missing: $1 — install with: $3"; missing=1; fi; }
    check "Rust (stable)"     "cargo --version"                   "https://rustup.rs"
    check "Rust 1.85 (MSRV)"  "rustup run 1.85 cargo --version"   "rustup toolchain install 1.85"
    check "thumbv7em target"  "rustup target list --installed | grep -q thumbv7em-none-eabihf" "rustup target add thumbv7em-none-eabihf"
    check "wasm32 target"     "rustup target list --installed | grep -q wasm32-unknown-unknown" "rustup target add wasm32-unknown-unknown"
    check "cargo-deny"        "cargo deny --version"              "cargo install --locked cargo-deny"
    check "cargo-hack"        "cargo hack --version"              "cargo install --locked cargo-hack"
    check "python3 (refresh)" "python3 -c 'import tomllib, zoneinfo'"      "https://www.python.org"
    check "zola (docs site)"  "zola --version"                    "https://www.getzola.org/documentation/getting-started/installation/"
    [ $missing = 0 ] && echo "all tools present"

test:
    cargo test --all-features

tooling:
    python3 -I tests/test_release.py
    python3 -I tests/quick_start.py
    python3 -I tests/data/test_refresh.py

lint:
    cargo fmt --all -- --check
    cargo clippy --all-targets --all-features
    RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --all-features
    # As docs.rs builds it, with its nightly-only features.
    RUSTC_BOOTSTRAP=1 RUSTDOCFLAGS="-D warnings --cfg docsrs" cargo doc --no-deps --all-features --target-dir target/docsrs

fmt:
    cargo fmt --all

# Without std and without an allocator.
no-std:
    cargo build --lib --target thumbv7em-none-eabihf
    cargo build --lib --target thumbv7em-none-eabihf --features serde,time
    cargo build --lib --target wasm32-unknown-unknown

# Money is decimal: no floating-point type anywhere in the library.
no-floats:
    ! grep -rnwE 'f32|f64' src/

# Every feature on its own.
hack:
    cargo hack check --each-feature --no-dev-deps

examples:
    cargo run --example rate -- --kw 9.8 --since 2026-08-15
    cargo run --example premium
    cargo run --example tomorrow
    cargo run --example settle_month
    cargo run --example support_end
    cargo run --example feed_in_cap
    cargo run --example eeg_2027

deny:
    cargo deny check

# The declared minimum toolchain builds the library with every feature.
msrv:
    cargo +1.85 build --lib --all-features

# The TSOs' tables and the prices up to today, and the scoreboard page from them.
# refresh.yml does the same every month and proposes the result.
refresh:
    python3 -I tests/data/refresh.py
    git diff --stat -- tests/data site/content/docs/scoreboard.md

# The documentation site, served with live reload.
site:
    zola --root site serve

# The site built with its internal links checked, as the Pages workflow builds it.
site-build:
    zola --root site build
    python3 -I tests/test_site.py
