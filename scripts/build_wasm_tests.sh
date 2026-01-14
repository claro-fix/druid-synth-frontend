#!/usr/bin/env bash
set -euo pipefail

# Build all wasm-bindgen-test tests for manual browser run without wasm-pack.
# Outputs into ./target/wasm-tests/ with index.html harness.

ROOT_DIR=$(cd "$(dirname "$0")/.." && pwd)
cd "$ROOT_DIR"

TARGET_DIR="target/wasm32-unknown-unknown/debug"
OUT_DIR="target/wasm-tests"
PKG_DIR="$OUT_DIR/pkg"
REQUIRED_WBG_VERSION="0.2.88"

mkdir -p "$PKG_DIR"

# Ensure target installed
if ! rustup target list --installed | grep -q "wasm32-unknown-unknown"; then
  rustup target add wasm32-unknown-unknown
fi

# 1) Build tests to wasm (this compiles test binaries to .wasm under deps)
RUSTFLAGS="" \
  cargo test --target wasm32-unknown-unknown --no-run --features force-webdriver

# 2) Only include browser DOM tests: match test stems from tests/*_wasm.rs
TEST_STEMS=()
for DIR in tests tests_wasm; do
  if [ -d "$DIR" ]; then
    while IFS= read -r f; do
      stem=$(basename "$f" .rs)
      TEST_STEMS+=("$stem")
    done < <(find "$DIR" -maxdepth 1 -type f -name "*_wasm.rs" | sort)
  fi
done
WASM_FILES=()
for stem in "${TEST_STEMS[@]}"; do
  # find matching wasm for this stem
  f=$(find "$TARGET_DIR/deps" -maxdepth 1 -type f -name "${stem}-*.wasm" | head -n1 || true)
  if [ -n "$f" ]; then WASM_FILES+=("$f"); fi
done

if [ ${#WASM_FILES[@]} -eq 0 ]; then
  echo "No wasm test artifacts found under $TARGET_DIR" >&2
  exit 1
fi

# 3) Generate JS glue using wasm-bindgen (ensure installed and version-matched)
ensure_wasm_bindgen() {
  if ! command -v wasm-bindgen >/dev/null 2>&1; then
    echo "Installing wasm-bindgen-cli $REQUIRED_WBG_VERSION (cargo)..." >&2
    cargo install wasm-bindgen-cli --version "$REQUIRED_WBG_VERSION" --locked
  else
    local installed
    installed=$(wasm-bindgen --version | awk '{print $2}')
    if [ "$installed" != "$REQUIRED_WBG_VERSION" ]; then
      echo "Updating wasm-bindgen-cli from $installed to $REQUIRED_WBG_VERSION..." >&2
      cargo install wasm-bindgen-cli --version "$REQUIRED_WBG_VERSION" --locked --force
    fi
  fi

  # wasm-bindgen-cli ships wasm-bindgen-test-runner; ensure it is on PATH too
  if ! command -v wasm-bindgen-test-runner >/dev/null 2>&1; then
    echo "wasm-bindgen-test-runner missing; reinstalling wasm-bindgen-cli $REQUIRED_WBG_VERSION..." >&2
    cargo install wasm-bindgen-cli --version "$REQUIRED_WBG_VERSION" --locked --force
  fi
}

ensure_wasm_bindgen

if ! wasm-bindgen --help | grep -q -- "--test"; then
  echo "wasm-bindgen appears to lack --test support; expected $REQUIRED_WBG_VERSION with test harness support." >&2
  exit 1
fi

# Clean output pkg
rm -rf "$PKG_DIR"/*

TEST_NAMES=()
for wasm in "${WASM_FILES[@]}"; do
  base=$(basename "$wasm")
  stem="${base%.wasm}"
  echo "Processing $base"
  wasm-bindgen "$wasm" \
    --target web \
    --no-typescript \
    --test \
    --out-dir "$PKG_DIR/$stem"

  entry_js=$(ls "$PKG_DIR/$stem"/*.js | head -n1 || true)
  if [ -z "$entry_js" ]; then
    echo "No JS glue generated for $stem" >&2
    continue
  fi
  entry_base=$(basename "$entry_js")
  TEST_NAMES+=("$stem")

  # Runner HTML with direct import of the generated JS file
  cat > "$PKG_DIR/$stem/index.html" <<HTML
<!doctype html>
<html>
  <head>
    <meta charset="utf-8" />
    <meta name="viewport" content="width=device-width, initial-scale=1" />
    <title>$stem – wasm test</title>
    <style>body{font-family:sans-serif;margin:24px} code{background:#eee;padding:2px 4px;border-radius:4px}</style>
  </head>
  <body>
    <h1>$stem (wasm-bindgen-test)</h1>
    <p>Manual mode detected if <code>?manual=1</code> is present in the URL or <code>localStorage.NO_HEADLESS = "1"</code>.</p>
    <div id="log"></div>
    <script type="module">
      const ensureLog = () => {
        const existing = document.getElementById('log');
        if (existing) return existing;
        const fallback = document.createElement('div');
        fallback.id = 'log';
        document.body.appendChild(fallback);
        return fallback;
      };
      const log = (m) => {
        const container = ensureLog();
        const p = document.createElement('div');
        p.textContent = m;
        container.appendChild(p);
      };

      const attachSaver = () => {
        if (document.getElementById('download-render')) return;
        const canvas = document.querySelector('canvas');
        const img = document.querySelector('img');
        let href = '';
        let label = '';
        if (canvas && typeof canvas.toDataURL === 'function') {
          href = canvas.toDataURL('image/png');
          label = 'Download canvas PNG';
        } else if (img && img.src) {
          href = img.src;
          label = 'Download render image';
        } else {
          return;
        }
        const link = document.createElement('a');
        link.id = 'download-render';
        link.href = href;
        link.download = 'render.png';
        link.textContent = label;
        link.style.display = 'inline-block';
        link.style.marginTop = '12px';
        document.body.appendChild(link);
      };

      const observer = new MutationObserver(() => attachSaver());
      observer.observe(document.body, { subtree: true, childList: true });
      attachSaver();
      try {
        import('./$entry_base').then(async (mod) => {
          // Initialize (wasm-bindgen normally auto-starts; safeguard explicit call if exported default is init)
          if (mod && typeof mod.default === 'function') {
            await mod.default();
          }
          if (mod.__wbg_test_runtime && typeof mod.__wbg_test_runtime.run === 'function') {
            mod.__wbg_test_runtime.run();
            log('Test runtime started (see console for individual test logs).');
          } else {
            log('Loaded module but no __wbg_test_runtime; check console.');
          }
        }).catch(e => { console.error(e); log('Import failed: '+ e); });
      } catch(e) { console.error(e); log('Setup error: '+ e); }
    </script>
  </body>
</html>
HTML
done

# Top-level index after processing all tests
ALL_INDEX="$OUT_DIR/index.html"
: > "$ALL_INDEX"
{
  echo "<!doctype html>\n<html><head><meta charset=\"utf-8\"><title>All wasm tests</title>"
  echo "<meta name=\"viewport\" content=\"width=device-width,initial-scale=1\"/></head><body>"
  echo "<h1>pf-synth-preset-editor wasm tests</h1>"
  echo "<p>Open a test link with <code>?manual=1</code> appended to bypass WebDriver.</p>"
  for name in "${TEST_NAMES[@]}"; do
    echo "<div><a href=\"pkg/${name}/index.html?manual=1\">${name}</a></div>"
  done
  echo "</body></html>"
} >> "$ALL_INDEX"

# Provide a tiny static server hint
cat > "$OUT_DIR/README.txt" <<EOF
How to serve locally:

python3 -m http.server -d "$OUT_DIR" 8080
# Then open http://localhost:8080/index.html in Chrome.
EOF

echo "\nBuilt wasm tests into $OUT_DIR. Serve that directory over HTTP and open in Chrome."