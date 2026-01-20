#!/usr/bin/env bash
set -euo pipefail

# Headless wasm-bindgen-test runner for browser-targeted tests (Chrome/Firefox).
# Uses wasm-bindgen-test-runner via Cargo target runner and WebDriver.

ROOT_DIR=$(cd "$(dirname "$0")/.." && pwd)
cd "$ROOT_DIR"

TARGET_TRIPLE="wasm32-unknown-unknown"
PACKAGE="pf-synth-preset-editor"
FEATURES=${FEATURES:-"force-webdriver test-api"}

# Ensure target installed
if ! rustup target list --installed | grep -q "$TARGET_TRIPLE"; then
  rustup target add "$TARGET_TRIPLE"
fi

# Ensure wasm-bindgen-cli (includes wasm-bindgen-test-runner) matches Cargo.lock
LOCK_VERSION=$(grep -A1 'name = "wasm-bindgen"' Cargo.lock | sed -n 's/version = "\(.*\)"/\1/p' | head -n1)
CLI_VERSION=${WASM_BINDGEN_CLI_VERSION:-$LOCK_VERSION}
if [ -z "$CLI_VERSION" ]; then
  CLI_VERSION="0.2.100"
fi

ensure_cli() {
  if command -v wasm-bindgen >/dev/null 2>&1; then
    local current
    current=$(wasm-bindgen --version 2>/dev/null | awk '{print $2}')
    if [ "$current" = "$CLI_VERSION" ]; then
      return
    fi
  fi
  echo "Installing wasm-bindgen-cli $CLI_VERSION (locked to Cargo.lock)..." >&2
  cargo install wasm-bindgen-cli --version "$CLI_VERSION" --locked --force
}

ensure_cli
BIN_VERSION=$(wasm-bindgen --version 2>/dev/null | awk '{print $2}')
echo "Using wasm-bindgen-cli ${BIN_VERSION:-unknown} (expected $CLI_VERSION)"

pick_driver() {
  if [ -n "${CHROMEDRIVER:-}" ]; then
    echo "chrome"
    return
  fi
  if [ -n "${GECKODRIVER:-}" ]; then
    echo "firefox"
    return
  fi
  if command -v chromedriver >/dev/null 2>&1; then
    export CHROMEDRIVER=$(command -v chromedriver)
    echo "chrome"
    return
  fi
  if command -v geckodriver >/dev/null 2>&1; then
    export GECKODRIVER=$(command -v geckodriver)
    echo "firefox"
    return
  fi
  echo "" && return
}

BROWSER=$(pick_driver)
if [ -z "$BROWSER" ]; then
  echo "No WebDriver found. Set CHROMEDRIVER or GECKODRIVER (on PATH) to run headless." >&2
  exit 1
fi

export WASM_BINDGEN_TEST_TIMEOUT=${WASM_BINDGEN_TEST_TIMEOUT:-120}
export WASM_BINDGEN_USE_BROWSER=1
# Provide explicit webdriver capabilities (e.g., --no-sandbox for CI) if present.
if [ -z "${WASM_BINDGEN_TEST_WEBDRIVER_JSON:-}" ] && [ -f "$ROOT_DIR/webdriver.json" ]; then
  export WASM_BINDGEN_TEST_WEBDRIVER_JSON="$ROOT_DIR/webdriver.json"
fi

# wasm-bindgen-test-runner defaults to headless; NO_HEADLESS=1 opt-out for debugging
if [ "${NO_HEADLESS:-0}" = "1" ]; then
  echo "NO_HEADLESS=1 is set; tests will open a browser. Unset to stay headless." >&2
fi

echo "Running wasm-bindgen browser tests headless via $BROWSER WebDriver..."
cargo test \
  -p "$PACKAGE" \
  --target "$TARGET_TRIPLE" \
  --features "$FEATURES" \
  -- --nocapture
