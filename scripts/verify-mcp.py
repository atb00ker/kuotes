"""Exercise the MCP binary against a disposable live Kuotes API."""
import json
import os
import subprocess
import sys
import urllib.error
import urllib.request
import uuid

BASE = os.environ.get("KUOTES_API_URL", "http://127.0.0.1:3000")
TOKEN = os.environ["KUOTES_EDIT_TOKEN"]


class MCP:
    def __init__(self, token):
        env = os.environ.copy()
        env.pop("KUOTES_EDIT_TOKEN", None)
        if token:
            env["KUOTES_EDIT_TOKEN"] = token
        self.process = subprocess.Popen(
            [sys.argv[1]], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True, env=env
        )
        self.index = 0
        self.call("initialize", {
            "protocolVersion": "2025-11-25",
            "capabilities": {},
            "clientInfo": {"name": "kuotes-smoke", "version": "1"},
        })
        self.send({"method": "notifications/initialized"})

    def send(self, message):
        self.process.stdin.write(json.dumps({"jsonrpc": "2.0", **message}) + "\n")
        self.process.stdin.flush()

    def call(self, method, params=None):
        self.index += 1
        self.send({"id": self.index, "method": method, "params": params or {}})
        while line := self.process.stdout.readline():
            response = json.loads(line)
            if response.get("id") == self.index:
                return response

        raise AssertionError(f"MCP process exited: {method}")

    def tool(self, name, arguments=None, *, denied=False):
        reply = self.call("tools/call", {"name": name, "arguments": arguments or {}})
        if denied:
            assert "error" in reply or reply["result"].get("isError")
            assert TOKEN not in json.dumps(reply)
            return

        result = reply["result"]
        assert not result.get("isError"), result
        return result["structuredContent"]

    def __enter__(self):
        return self

    def __exit__(self, *_):
        self.process.stdin.close()
        self.process.wait(timeout=10)


def http(path, method="GET", body=None, token=None):
    headers = {}
    if body is not None:
        headers["Content-Type"] = "application/json"
    if token:
        headers["Authorization"] = f"Bearer {token}"
    request = urllib.request.Request(
        BASE + path, json.dumps(body).encode() if body is not None else None, headers, method=method
    )
    with urllib.request.urlopen(request, timeout=5) as response:
        return json.load(response), response.headers


def main():
    suffix = uuid.uuid4().hex
    with MCP(TOKEN) as client:
        listing = client.call("tools/list")["result"]["tools"]
        assert {tool["name"] for tool in listing} == {
            "random_quote", "list_quotes", "get_quote", "get_download_url",
            "create_quote", "update_quote", "delete_quote",
        }
        assert TOKEN not in json.dumps(listing)
        assert client.tool("list_quotes")["quotes"] == []
        client.tool("random_quote", denied=True)
        client.tool("get_quote", {"reference": "YQ"}, denied=True)
        client.tool("create_quote", {"quote": "  ", "author": "test"}, denied=True)
        quote = f"Test quote {suffix}\n🌏"
        creation = client.tool("create_quote", {"quote": quote, "author": "Test author", "category": "political"})
        ref = creation["reference"]
        try:
            assert client.tool("random_quote") == creation
            stored, _ = http("/quotes/" + ref)
            assert set(stored) == {"quote", "author", "notes", "date_added", "category"}
            assert creation["quote"] == stored
            for token in [None, "wrong"]:
                with MCP(token) as reader:
                    assert creation in reader.tool("list_quotes")["quotes"]
                    assert reader.tool("get_quote", {"reference": ref}) == creation
                    reader.tool("random_quote")
                    reader.tool("delete_quote", {"reference": ref}, denied=True)
                    reader.tool("update_quote", {"reference": ref, "category": None}, denied=True)
            client.tool("update_quote", {"reference": ref, "date_added": "2020-01-01"}, denied=True)
            updated = client.tool("update_quote", {"reference": ref, "category": None, "notes": "MCP edit"})
            assert updated["quote"]["category"] is None
            assert updated["quote"]["notes"] == "MCP edit"
            assert updated["quote"]["date_added"] == stored["date_added"]
            changed, _ = http("/quotes/" + ref, "PATCH", {"notes": "HTTP edit"}, TOKEN)
            assert client.tool("get_quote", {"reference": ref})["quote"] == changed
            download = client.tool("get_download_url")["url"]
            with urllib.request.urlopen(download, timeout=5) as response:
                assert changed in json.load(response)
        finally:
            assert client.tool("delete_quote", {"reference": ref})["deleted"] is True
        assert all(entry["reference"] != ref for entry in client.tool("list_quotes")["quotes"])
        try:
            http("/quotes/" + ref)
        except urllib.error.HTTPError as error:
            assert error.code == 404
        else:
            raise AssertionError("Deleted quote remains accessible")
    print("MCP discovery, JSON contract, authorization, CRUD and HTTP interoperability passed")


main()
