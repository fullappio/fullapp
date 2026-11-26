"""Cache the pictures, animations and fonts the templates use, so a cloned template shows them without network.

The templates name their files by address: their own uploads as `projects/<project>/assets/<key>/<name>` (kept in
FlutterFlow's storage bucket, sometimes written with the bucket's whole address), and pictures from the web
(picsum.photos, unsplash, imgur, firebasestorage…). Each is downloaded once into the cache folder
(`$FULLAPP_TEMPLATE_ASSETS`, else `marketplace-local/template-assets`):

    <cache>/<sha256 of the reference>[:2]/<sha256><extension found from the content>
    <cache>/index.json   {reference: "ab/ab12….png"}   what `ff_import::marketplace_project_at` reads
    <cache>/errors.json  {reference: "HTTP Error 404: Not Found"}   addresses that couldn't be fetched (dead)

Safe to resume: files already there aren't fetched again (`--refresh` does), errors are retried (`--retry-dead` for
the 404s too). Videos and sounds aren't cached: the canvas doesn't play them.
"""
import argparse
import concurrent.futures
import hashlib
import json
import os
import re
import shutil
import time
from http.client import HTTPException
from pathlib import Path
from urllib.error import HTTPError
from urllib.parse import quote, unquote, urlsplit
from urllib.request import Request, urlopen

from download import ROOT

BUCKET = "https://storage.googleapis.com/flutterflow-io-6f20.appspot.com/"
MEDIA = {".png", ".jpg", ".jpeg", ".gif", ".webp", ".svg", ".avif", ".bmp", ".ico", ".json", ".riv", ".ttf", ".otf"}
SKIPPED = {".mp4", ".mov", ".webm", ".m4v", ".mp3", ".wav", ".m4a", ".aac", ".ogg", ".pdf"}
HOSTS = ("picsum.photos", "images.unsplash.com", "source.unsplash.com", "plus.unsplash.com", "i.imgur.com", "imgur.com",
         "firebasestorage.googleapis.com", "storage.googleapis.com", "images.pexels.com", "cdn.pixabay.com",
         "lottie.host", "assets.lottiefiles.com", "lottiefiles.com", "i.pravatar.cc", "randomuser.me", "ui-avatars.com",
         "res.cloudinary.com", "img.icons8.com", "cdn-icons-png.flaticon.com", "dummyimage.com", "via.placeholder.com",
         "placehold.co", "i.ibb.co", "raw.githubusercontent.com")
MAX_BYTES = 64 << 20
EMBEDDED = re.compile(r"(?:https?://|(?<![\w/])projects/|(?<![\w/])teams/)[^\s\"'\\<>]+")


def cache_dir():
    return Path(os.environ.get("FULLAPP_TEMPLATE_ASSETS") or ROOT / "template-assets")


def reference(value, media_field=False):
    """The reference a string makes to a file, normalised (`projects/…` or `teams/…` for the bucket's own, a stray
    trailing backslash dropped), or None. A web address without a media extension counts on a known picture host,
    or in a field holding a picture (`media_field`: a path or image field)."""
    if not isinstance(value, str):
        return None
    if value.startswith("data:image/") and ";base64," in value[:64]:
        return value if len(value) < 8 << 20 else None
    if len(value) > 2048 or "\n" in value:
        return None
    v = value.strip().rstrip("\\").strip()
    if v.startswith(BUCKET):
        v = v[len(BUCKET):]
    if v.startswith(("projects/", "teams/")):
        v = unquote(v)
        parts = v.split("/")
        return v if len(parts) >= 5 and parts[2] == "assets" and parts[4] and ".." not in parts else None
    if not v.startswith(("http://", "https://")):
        return None
    try:
        url = urlsplit(v)
    except ValueError:
        return None
    suffix = Path(unquote(url.path)).suffix.lower()
    if suffix in SKIPPED:
        return None
    if suffix in MEDIA or any(url.hostname == h or (url.hostname or "").endswith("." + h) for h in HOSTS):
        return v
    if media_field and (not suffix or len(suffix) > 6):
        return v
    return None


def url_of(ref):
    return BUCKET + quote(ref) if ref.startswith(("projects/", "teams/")) else ref.replace(" ", "%20")


def name_of(ref, ext):
    key = hashlib.sha256(ref.encode()).hexdigest()
    return f"{key[:2]}/{key}{ext}"


def sniff(head, content_type, ref):
    """The file's extension, from its first bytes, else its type, else its address."""
    for magic, ext in [(b"\x89PNG", ".png"), (b"\xff\xd8\xff", ".jpg"), (b"GIF8", ".gif"), (b"RIFF", ".webp"), (b"BM", ".bmp"),
                       (b"\x00\x01\x00\x00", ".ttf"), (b"OTTO", ".otf"), (b"true", ".ttf"), (b"RIVE", ".riv"), (b"\x00\x00\x01\x00", ".ico")]:
        if head.startswith(magic):
            return ext
    if head[4:12] in (b"ftypavif", b"ftypavis"):
        return ".avif"
    text = head.lstrip()[:200].lower()
    if text.startswith(b"<svg") or (text.startswith(b"<?xml") and b"<svg" in head.lower()):
        return ".svg"
    if text.startswith(b"{") or text.startswith(b"["):
        return ".json"
    for t, ext in [("png", ".png"), ("jpeg", ".jpg"), ("gif", ".gif"), ("webp", ".webp"), ("svg", ".svg"), ("json", ".json")]:
        if t in (content_type or ""):
            return ext
    suffix = Path(unquote(urlsplit(url_of(ref)).path)).suffix.lower()
    return suffix if suffix in MEDIA else ".bin"


def collect():
    """Every reference in the templates, with the templates using it."""
    refs = {}

    def walk(v, item, media):
        if isinstance(v, dict):
            for k, x in v.items():
                low = k.lower()
                walk(x, item, media or "path" in low or "image" in low or "avatar" in low or "photo" in low)
        elif isinstance(v, list):
            for x in v:
                walk(x, item, media)
        else:
            ref = reference(v, media)
            if ref:
                refs.setdefault(ref, set()).add(item)
            elif isinstance(v, str) and ("http" in v or "projects/" in v):
                # Addresses inside a text: JSON kept as a string (a data default, a sample response).
                for found in EMBEDDED.findall(v):
                    ref = reference(found, media)
                    if ref:
                        refs.setdefault(ref, set()).add(item)

    for decoded in sorted((ROOT / "decoded").glob("*.json")):
        walk(json.loads(decoded.read_text()), decoded.stem, False)
    return refs


def fetch(ref, cache, index, refresh=False):
    if not refresh and ref in index and (cache / index[ref]).is_file():
        return ref, index[ref], None
    if ref.startswith("data:"):
        # An inline picture: written out as a file like the others.
        import base64
        try:
            body = base64.b64decode(ref.split(",", 1)[1])
        except ValueError as exc:
            return ref, None, str(exc)
        name = name_of(ref, sniff(body[:512], ref[5:ref.find(";")], ref))
        (cache / name).parent.mkdir(parents=True, exist_ok=True)
        (cache / name).write_bytes(body)
        return ref, name, None
    url = url_of(ref)
    for attempt in range(3):
        tmp = cache / f"tmp-{os.getpid()}-{hashlib.sha1(ref.encode()).hexdigest()}.part"
        try:
            request = Request(url, headers={"User-Agent": "Mozilla/5.0 (template asset cache)"})
            with urlopen(request, timeout=45) as response, tmp.open("wb") as dest:
                content_type = response.headers.get_content_type()
                if content_type == "text/html":
                    raise ValueError("Unexpected response type text/html")
                shutil.copyfileobj(response, dest)
            size = tmp.stat().st_size
            if not size or size > MAX_BYTES:
                raise ValueError(f"Unexpected size {size}")
            with tmp.open("rb") as f:
                ext = sniff(f.read(512), content_type, ref)
            name = name_of(ref, ext)
            (cache / name).parent.mkdir(parents=True, exist_ok=True)
            tmp.replace(cache / name)
            return ref, name, None
        except (OSError, HTTPException, ValueError) as exc:
            tmp.unlink(missing_ok=True)
            if attempt == 2 or isinstance(exc, HTTPError) and exc.code in (400, 401, 403, 404, 410):
                return ref, None, str(exc)
            time.sleep(2 ** attempt)


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--workers", type=int, default=16)
    parser.add_argument("--refresh", action="store_true", help="Fetch the cached files again")
    parser.add_argument("--retry-dead", action="store_true", help="Try the addresses that answered 404/403 again")
    args = parser.parse_args()
    cache = cache_dir()
    cache.mkdir(parents=True, exist_ok=True)
    index_path, errors_path = cache / "index.json", cache / "errors.json"
    index = json.loads(index_path.read_text()) if index_path.is_file() else {}
    old_errors = json.loads(errors_path.read_text()) if errors_path.is_file() else {}
    old_errors = {r: e["error"] if isinstance(e, dict) else e for r, e in old_errors.items()}
    refs = collect()
    jobs = [r for r in refs if args.retry_dead or not any(c in old_errors.get(r, "") for c in ("404", "403", "410", "400", "401"))]
    errors = {r: e for r, e in old_errors.items() if r in refs and r not in jobs}
    with concurrent.futures.ThreadPoolExecutor(max_workers=args.workers) as pool:
        for n, (ref, name, err) in enumerate(pool.map(lambda r: fetch(r, cache, index, args.refresh), jobs), 1):
            if name:
                index[ref] = name
                errors.pop(ref, None)
            else:
                errors[ref] = err
            if n % 500 == 0:
                print(n, "/", len(jobs), "errors", len(errors), flush=True)
                index_path.write_text(json.dumps(index, sort_keys=True))
    index_path.write_text(json.dumps(index, sort_keys=True))
    errors_path.write_text(json.dumps({r: {"error": e, "templates": sorted(refs.get(r, ()))} for r, e in sorted(errors.items())}, indent=1))
    print(f"{len(refs)} references in {len({t for s in refs.values() for t in s})} templates: {len(index)} cached, {len(errors)} unreachable -> {cache}")


if __name__ == "__main__":
    main()
