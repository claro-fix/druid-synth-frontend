#!/usr/bin/env python3
import contextlib
import http.server
import os
import socket
import socketserver
import subprocess
import sys
import time
import urllib.error
import urllib.parse
import urllib.request
from pathlib import Path

ROOT = (Path(__file__).parent / "target/wasm-tests").resolve()
BACKEND_HOST = "127.0.0.1"
BACKEND_PORT = 8080
BACKEND = f"http://{BACKEND_HOST}:{BACKEND_PORT}"
FRONTEND_PORT = 9999


def port_in_use(host: str, port: int) -> bool:
    with contextlib.closing(socket.socket(socket.AF_INET, socket.SOCK_STREAM)) as sock:
        sock.settimeout(0.5)
        return sock.connect_ex((host, port)) == 0


def wait_for_port(host: str, port: int, timeout: float = 120.0) -> bool:
    start = time.time()
    while time.time() - start < timeout:
        if port_in_use(host, port):
            return True
        time.sleep(0.2)
    return False


class Handler(http.server.SimpleHTTPRequestHandler):
    def translate_path(self, path):
        parsed = urllib.parse.urlsplit(path)
        return str(ROOT / parsed.path.lstrip("/"))

    def do_POST(self):
        parsed = urllib.parse.urlsplit(self.path)
        if parsed.path.startswith("/api/"):
            length = int(self.headers.get("Content-Length", "0"))
            body = self.rfile.read(length)
            backend_path = parsed.path
            if parsed.query:
                backend_path = f"{backend_path}?{parsed.query}"
            req = urllib.request.Request(
                BACKEND + backend_path,
                data=body,
                headers={"Content-Type": self.headers.get("Content-Type", "application/json")},
                method="POST",
            )
            try:
                with urllib.request.urlopen(req) as resp:
                    self.send_response(resp.status)
                    for k, v in resp.headers.items():
                        if k.lower() != "transfer-encoding":
                            self.send_header(k, v)
                    self.end_headers()
                    self.wfile.write(resp.read())
            except urllib.error.HTTPError as e:
                self.send_response(e.code)
                self.end_headers()
                self.wfile.write(e.read())
            except urllib.error.URLError as e:
                self.send_response(502)
                self.end_headers()
                self.wfile.write(str(e).encode())
            return
        super().do_POST()


def start_backend_if_needed():
    if port_in_use(BACKEND_HOST, BACKEND_PORT):
        print(f"Backend already running on {BACKEND}. Reusing existing instance.")
        return None

    cmd = ["cargo", "run", "-p", "pf-synth-backend"]
    try:
        proc = subprocess.Popen(cmd, cwd=Path(__file__).parent)
    except OSError as e:
        print(f"Failed to launch backend: {e}")
        sys.exit(1)

    # Allow override via BACKEND_START_TIMEOUT env (seconds)
    try:
        backend_timeout = float(os.environ.get("BACKEND_START_TIMEOUT", "120"))
    except Exception:
        backend_timeout = 120.0

    print(f"Waiting for backend on {BACKEND} (timeout {int(backend_timeout)}s)...")
    start = time.time()
    while time.time() - start < backend_timeout:
        if port_in_use(BACKEND_HOST, BACKEND_PORT):
            print(f"Started backend on {BACKEND} (pid {proc.pid}).")
            return proc
        elapsed = int(time.time() - start)
        if elapsed > 0 and elapsed % 5 == 0:
            print(f"... still waiting for backend (elapsed {elapsed}s)")
        time.sleep(0.2)

    print(f"Backend failed to start on {BACKEND} within timeout.")
    proc.terminate()
    try:
        proc.wait(timeout=5)
    except subprocess.TimeoutExpired:
        proc.kill()
    sys.exit(1)


def build_wasm_tests():
    script = Path(__file__).parent / "scripts" / "build_wasm_tests.sh"
    if not script.exists():
        print(f"Build script not found at {script}.")
        sys.exit(1)
    print("Building wasm tests (one-stop entrypoint)...")
    try:
        subprocess.check_call(["bash", str(script)], cwd=Path(__file__).parent)
    except subprocess.CalledProcessError as e:
        print(f"Wasm test build failed with exit code {e.returncode}.")
        sys.exit(e.returncode)
    if not ROOT.exists():
        print(f"Wasm test artifacts not found at {ROOT} after build.")
        sys.exit(1)


def main():
    if port_in_use("127.0.0.1", FRONTEND_PORT):
        print(f"Port {FRONTEND_PORT} is already in use. Refusing to start frontend server.")
        sys.exit(0)

    build_wasm_tests()

    backend_proc = start_backend_if_needed()

    socketserver.TCPServer.allow_reuse_address = True
    with socketserver.TCPServer(("0.0.0.0", FRONTEND_PORT), Handler) as httpd:
        print(f"Serving wasm tests from {ROOT} on http://127.0.0.1:{FRONTEND_PORT}")
        try:
            httpd.serve_forever()
        except KeyboardInterrupt:
            print("Shutting down...")
        finally:
            httpd.shutdown()
            if backend_proc:
                backend_proc.terminate()
                with contextlib.suppress(subprocess.TimeoutExpired):
                    backend_proc.wait(timeout=5)


if __name__ == "__main__":
    main()