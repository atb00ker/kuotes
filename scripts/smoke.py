"""Exercise the public HTTP contract against disposable quote stores."""

import base64
import concurrent.futures
import contextlib
import datetime
import json
import os
from pathlib import Path
import socket
import subprocess
import tempfile
import time
import urllib.error
import urllib.request
import uuid


TOKEN = "kuotes-smoke-token"
BINARY = Path(os.environ.get("KUOTES_API_BINARY", "target/debug/kuotes-api")).resolve()


def request(origin, route, status=200, method="GET", body=None, token=None):
    headers = {"Content-Type": "application/json"} if body is not None else {}
    if token is not None:
        headers["Authorization"] = f"Bearer {token}"
    payload = json.dumps(body).encode() if body is not None else None
    message = urllib.request.Request(origin + route, payload, headers, method=method)
    try:
        response = urllib.request.urlopen(message, timeout=5)
    except urllib.error.HTTPError as error:
        response = error
    with response:
        data = response.read()
        decoded = json.loads(data) if data else None
        assert response.code == status, (method, route, response.code, decoded)
        return decoded, response.headers


@contextlib.contextmanager
def running(directory, backend, database_url, token=TOKEN):
    with socket.socket() as listener:
        listener.bind(("127.0.0.1", 0))
        port = listener.getsockname()[1]
    origin = f"http://127.0.0.1:{port}"
    env = {
        **os.environ,
        "KUOTES_STORE": backend,
        "KUOTES_BIND": f"127.0.0.1:{port}",
        "KUOTES_PUBLIC_URL": origin,
        "KUOTES_EDIT_TOKEN": token,
        "KUOTES_DATABASE_URL": database_url,
        "KUOTES_JSON_PATH": str(directory / "quotes.json"),
    }
    with (directory / "server.log").open("w+") as log:
        process = subprocess.Popen([BINARY], env=env, stdout=log, stderr=log)
        try:
            for _ in range(100):
                try:
                    request(origin, "/health", 204)
                    break
                except urllib.error.URLError:
                    if process.poll() is not None:
                        break
                    time.sleep(0.05)
            else:
                raise AssertionError("API did not start")
            if process.poll() is not None:
                log.seek(0)
                raise AssertionError(log.read())
            yield origin
        finally:
            if process.poll() is None:
                process.terminate()
                process.wait(timeout=5)


def check_store(directory, backend, database_url):
    quote = {"quote": f"Winter, 雪\n{uuid.uuid4()}", "author": "Example"}
    with running(directory, backend, database_url) as origin:
        assert request(origin, "/quotes")[0] == []
        request(origin, "/quotes/random", 404)
        null_character = base64.urlsafe_b64encode(b'["\\u0000", "Example"]').decode().rstrip("=")
        request(origin, f"/quotes/{null_character}", 404)
        for invalid_token in (None, "wrong"):
            request(origin, "/quotes", 401, "POST", quote, invalid_token)
        request(origin, "/quotes", 400, "POST", {"quote": "missing author"}, TOKEN)
        request(origin, "/quotes", 400, "POST", {**quote, "date_added": "2000-01-01"}, TOKEN)
        request(origin, "/quotes", 400, "POST", {**quote, "category": "invalid"}, TOKEN)
        record, headers = request(origin, "/quotes", 201, "POST", quote, TOKEN)
        assert set(record) == {"quote", "author", "notes", "date_added", "category"}
        assert record["notes"] is None and record["category"] is None
        datetime.date.fromisoformat(record["date_added"])
        path = "/quotes/" + headers["X-Quote-Reference"]
        assert request(origin, path)[0] == record
        assert request(origin, "/quotes/random")[0] == record
        request(origin, "/quotes", 409, "POST", quote, TOKEN)
        request(origin, path, 401, "PATCH", {"author": "changed"}, "wrong")
        request(origin, path, 401, "DELETE")
        request(origin, path, 400, "PATCH", {"author": None}, TOKEN)
        record, changed_headers = request(origin, path, 200, "PATCH", {
            "notes": "saved", "category": "political", "author": "Revised"
        }, TOKEN)
        request(origin, path, 404)
        path = "/quotes/" + changed_headers["X-Quote-Reference"]
        assert request(origin, path)[0] == record
        assert record["notes"] == "saved" and record["category"] == "political"
        additions = [{**quote, "author": f"Author {index}"} for index in range(4)]
        with concurrent.futures.ThreadPoolExecutor() as workers:
            created = list(workers.map(
                lambda item: request(origin, "/quotes", 201, "POST", item, TOKEN), additions
            ))
        assert len(request(origin, "/quotes")[0]) == 5
        for _, created_headers in created:
            request(origin, "/quotes/" + created_headers["X-Quote-Reference"], 200, "DELETE", token=TOKEN)
        link, _ = request(origin, "/quotes/download")
        assert link["url"] == origin + "/quotes/download.json"
        records, download_headers = request(origin, "/quotes/download.json")
        assert records == [record]
        assert 'attachment; filename="quotes.json"' == download_headers["Content-Disposition"]

    with running(directory, backend, database_url, token="") as origin:
        assert request(origin, path)[0] == record
        request(origin, path, 401, "DELETE", token=TOKEN)

    with running(directory, backend, database_url) as origin:
        updated, _ = request(origin, path, 200, "PATCH", {"notes": None, "category": None}, TOKEN)
        assert updated == {**record, "notes": None, "category": None}
        assert request(origin, path, 200, "DELETE", token=TOKEN)[0] == {"deleted": True}
        request(origin, path, 404)
        assert request(origin, "/quotes/download.json")[0] == []
    print(f"{backend}: HTTP CRUD, authorization, export, concurrency and restart passed")


def main():
    for backend in ("json", "sqlite", "postgres"):
        with tempfile.TemporaryDirectory(prefix="kuotes-smoke-", dir=Path.cwd() / "target") as scratch:
            directory = Path(scratch)
            database_url = f"sqlite://{directory / 'quotes.db'}?mode=rwc"
            if backend == "postgres":
                database_url = os.environ.get("KUOTES_TEST_POSTGRES_URL")
                if not database_url:
                    print("postgres: skipped (no disposable database URL)")
                    continue
            check_store(directory, backend, database_url)


if __name__ == "__main__":
    main()
