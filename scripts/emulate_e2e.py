#!/usr/bin/env python3
"""End-to-end checks against the local emulate services (https://emulate.dev).

    FULLAPP_EMULATE=http://mabzawork:4000 python3 scripts/emulate_e2e.py

The services listen on consecutive ports from the base port (4000):
GitHub 4001, Google 4002, Apple 4004, AWS 4007, Stripe 4009.
The seed (emulate/fullapp.yaml on mabzawork) creates the GitHub account
`fullapp-test` and its repository, the Google/Apple users and the Stripe
customer. No real account, network or API key is used.
"""
import base64
import json
import os
import sys
import urllib.error
import urllib.parse
import urllib.request

BASE = os.environ.get("FULLAPP_EMULATE", "http://mabzawork:4000").rstrip("/")
HOST = BASE.rsplit(":", 1)[0]
GITHUB = HOST + ":4001"
GOOGLE = HOST + ":4002"
APPLE = HOST + ":4004"
AWS = HOST + ":4007"
FIREBASE = HOST + ":9099"
FIRESTORE = HOST + ":8080"
SUPABASE = os.environ.get("FULLAPP_SUPABASE", HOST + ":4200")
PLAY = os.environ.get("FULLAPP_PLAY", HOST + ":4600")
STRIPE = HOST + ":4009"
TOKEN = os.environ.get("FULLAPP_GITHUB_TOKEN", "test_token_fullapp")


def request(method, url, data=None, headers=None, timeout=10):
    body = None
    h = dict(headers or {})
    if data is not None:
        if isinstance(data, dict):
            body = json.dumps(data).encode()
            h.setdefault("Content-Type", "application/json")
        elif isinstance(data, str):
            body = data.encode()
        else:
            body = data
    req = urllib.request.Request(url, data=body, headers=h, method=method)
    with urllib.request.urlopen(req, timeout=timeout) as r:
        raw = r.read()
        ctype = r.headers.get("Content-Type", "")
        return r.status, (json.loads(raw) if "json" in ctype and raw else raw)


def check(name, fn):
    try:
        fn()
    except Exception as e:  # noqa: BLE001 - the report wants the failing service
        print(f"FAIL {name}: {e}")
        return False
    print(f"PASS {name}")
    return True


def github():
    h = {"Authorization": f"Bearer {TOKEN}", "Accept": "application/vnd.github+json"}
    _, user = request("GET", GITHUB + "/user", headers=h)
    assert user["login"] == "fullapp-test", user
    _, repo = request("GET", GITHUB + "/repos/fullapp-test/fullapp-test", headers=h)
    assert repo["full_name"] == "fullapp-test/fullapp-test", repo
    content = base64.b64encode(b"FullApp emulate end-to-end\n").decode()
    path = GITHUB + "/repos/fullapp-test/fullapp-test/contents/e2e/hello.txt"
    sha = None
    try:
        _, existing = request("GET", path, headers=h)
        sha = existing.get("sha")
    except urllib.error.HTTPError as e:
        if e.code != 404:
            raise
    payload = {"message": "FullApp emulate end-to-end", "content": content}
    if sha:
        payload["sha"] = sha
    request("PUT", path, payload, h)
    _, got = request("GET", path, headers=h)
    assert got.get("content", "").replace("\n", "") == content, got


def stripe():
    auth = "Basic " + base64.b64encode(b"sk_test_fullapp:").decode()
    h = {"Authorization": auth, "Content-Type": "application/x-www-form-urlencoded"}
    form = urllib.parse.urlencode({"email": "fullapp-e2e@example.com", "name": "FullApp E2E"})
    _, customer = request("POST", STRIPE + "/v1/customers", form, h)
    assert customer["email"] == "fullapp-e2e@example.com", customer
    form = urllib.parse.urlencode({"amount": "2000", "currency": "usd", "customer": customer["id"]})
    _, intent = request("POST", STRIPE + "/v1/payment_intents", form, h)
    assert intent["amount"] == 2000 and intent["currency"] == "usd", intent
    _, again = request("GET", STRIPE + "/v1/payment_intents/" + intent["id"], headers=h)
    assert again["id"] == intent["id"], again


def google():
    _, d = request("GET", GOOGLE + "/.well-known/openid-configuration")
    assert "accounts.google.com" in d["issuer"] or "4002" in d["issuer"], d
    assert d["authorization_endpoint"].endswith("/o/oauth2/v2/auth"), d
    _, jwks = request("GET", GOOGLE + "/oauth2/v3/certs")
    assert jwks.get("keys"), jwks


def apple():
    _, d = request("GET", APPLE + "/.well-known/openid-configuration")
    assert "4004" in d["issuer"], d
    _, jwks = request("GET", APPLE + "/auth/keys")
    assert jwks.get("keys"), jwks




def supabase():
    key = "supabase_anon_key_example"
    h = {"apikey": key, "Authorization": "Bearer " + key}
    _, rows = request("GET", SUPABASE + "/rest/v1/todos?select=*", headers=h)
    assert any(r.get("title") == "FullApp E2E" for r in rows), rows
    _, token = request("POST", SUPABASE + "/auth/v1/token?grant_type=password", {"email": "fullapp@example.com", "password": "test1234"}, h)
    assert token.get("access_token"), token
    row = {"id": 9001, "title": "FullApp Supabase E2E", "completed": False}
    h2 = dict(h); h2["Prefer"] = "resolution=merge-duplicates"
    request("POST", SUPABASE + "/rest/v1/todos", row, h2)
    _, rows = request("GET", SUPABASE + "/rest/v1/todos?id=eq.9001&select=*", headers=h)
    assert rows and rows[0]["title"] == "FullApp Supabase E2E", rows

def firebase():
    email, password = "fullapp@example.com", "test1234"
    base = FIREBASE + "/identitytoolkit.googleapis.com/v1/accounts:"
    try:
        _, who = request("POST", base + "signInWithPassword?key=test", {"email": email, "password": password, "returnSecureToken": True})
    except urllib.error.HTTPError:
        _, who = request("POST", base + "signUp?key=test", {"email": email, "password": password, "returnSecureToken": True})
    assert who.get("idToken") and who.get("email") == email, who
    doc = FIRESTORE + "/v1/projects/demo-fullapp/databases/(default)/documents/e2e/fullapp"
    h = {"Authorization": "Bearer owner", "Content-Type": "application/json"}
    request("PATCH", doc, {"fields": {"name": {"stringValue": "FullApp"}, "ok": {"booleanValue": True}}}, h)
    _, got = request("GET", doc, headers=h)
    assert got["fields"]["name"]["stringValue"] == "FullApp" and got["fields"]["ok"]["booleanValue"] is True, got


def play():
    base = PLAY + "/androidpublisher/v3/applications/com.fullapp.test"
    _, edit = request("GET", base + "/edits")
    assert edit.get("id") == "fullapp-e2e-edit", edit
    status, _ = request("POST", base + "/edits")
    assert status == 200, status
    _, reviews = request("GET", base + "/reviews")
    assert reviews.get("kind") == "androidpublisher#reviewsList", reviews

def aws():
    status, body = request("GET", AWS + "/fullapp-e2e")
    assert status == 200, (status, body[:80])
    request("PUT", AWS + "/fullapp-e2e/e2e.txt", b"FullApp emulate end-to-end\n")
    status, body = request("GET", AWS + "/fullapp-e2e/e2e.txt")
    assert status == 200 and b"FullApp emulate" in body, (status, body[:80])


def main():
    print(f"emulate: {HOST}")
    results = [
        check("GitHub", github),
        check("Stripe", stripe),
        check("Google OIDC", google),
        check("Apple Sign In OIDC", apple),
        check("Firebase Auth/Firestore", firebase),
        check("Supabase Auth/PostgREST", supabase),
        check("Google Play Developer mock", play),
        check("AWS S3", aws),
    ]
    if not all(results):
        sys.exit(1)
    print("All emulate end-to-end checks passed.")


if __name__ == "__main__":
    main()
