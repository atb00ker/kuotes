import os
from pathlib import Path
import secrets
import socket
import subprocess
import sys
import tempfile
import time
import urllib.error
import urllib.request

with socket.socket() as sock:
    sock.bind(("127.0.0.1", 0))
    port = sock.getsockname()[1]

api_base = f"http://127.0.0.1:{port}"
environ = os.environ | {
    "KUOTES_API_URL": api_base,
    "KUOTES_BIND": f"127.0.0.1:{port}",
    "KUOTES_PUBLIC_URL": api_base,
    "KUOTES_EDIT_TOKEN": secrets.token_urlsafe(24),
}
with tempfile.TemporaryDirectory(dir=Path.cwd() / "target") as fixture:
    environ["KUOTES_STORE"] = "json"
    environ["KUOTES_JSON_PATH"] = str(Path(fixture) / "quotes.json")
    process = subprocess.Popen([sys.argv[1]], env=environ)
    try:
        for attempt in range(50):
            try:
                urllib.request.urlopen(api_base + "/health", timeout=1).close()
                break
            except urllib.error.URLError:
                assert process.poll() is None
                time.sleep(0.1)
        else:
            raise AssertionError("API did not start")
        subprocess.run(
            [sys.executable, str(Path(__file__).with_name("verify-mcp.py")), sys.argv[2]],
            env=environ, timeout=25, check=True,
        )
    finally:
        process.terminate()
        process.wait(timeout=5)
