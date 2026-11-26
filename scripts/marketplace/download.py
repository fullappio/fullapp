"""Cache the published catalogue media and free serialized templates. Safe to resume."""
import argparse
import concurrent.futures
import hashlib
import json
import os
from pathlib import Path
from http.client import HTTPException
import shutil
import time
from urllib.error import HTTPError
from urllib.parse import unquote, urlsplit
from urllib.request import urlopen

ROOT = Path(__file__).resolve().parents[2] / "marketplace-local"


def media_path(url):
    key = hashlib.sha256(url.encode()).hexdigest()
    suffix = Path(unquote(urlsplit(url).path)).suffix.lower()
    if suffix not in {".jpg", ".jpeg", ".gif", ".png", ".webp", ".avif"}:
        suffix = ".img"
    return f"media/{key[:2]}/{key}{suffix}"


def collect(group):
    if group == "sources":
        entries = json.loads((ROOT / "free-sources.json").read_text())
        return {f"templates/{e['id']}.pbtxt": e["source"] for e in entries if e["source"]}
    items = json.loads((ROOT / "catalog.json").read_text())["items"]
    urls = dict.fromkeys(u for i in items for u in
                         [i.get("cover_image_url"), *(i.get("gallery_image_urls") or []),
                          *(i.get("screenshot_urls") or [])] if u)
    return {media_path(u): u for u in urls}


def download(job, refresh=False):
    name, url = job
    path = ROOT / name
    if not refresh and path.is_file() and path.stat().st_size:
        return name, None
    path.parent.mkdir(parents=True, exist_ok=True)
    tmp = path.with_suffix(f".{os.getpid()}.part")
    for attempt in range(3):
        try:
            with urlopen(url, timeout=45) as response, tmp.open("wb") as dest:
                if response.headers.get_content_type() in ("text/html", "application/json"):
                    raise ValueError("Unexpected response type")
                shutil.copyfileobj(response, dest)
                length = response.headers.get("Content-Length")
            if not tmp.stat().st_size or (length and tmp.stat().st_size != int(length)):
                raise ValueError("Incomplete response")
            tmp.replace(path)
            return name, None
        except (OSError, HTTPException, ValueError) as exc:
            tmp.unlink(missing_ok=True)
            if attempt == 2 or isinstance(exc, HTTPError) and exc.code in (400, 401, 403, 404, 410):
                return name, str(exc)
            time.sleep(2 ** attempt)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("group", choices=["sources", "media"])
    parser.add_argument("--workers", type=int, default=16)
    parser.add_argument("--refresh", action="store_true", help="Replace cached files, including updated template versions")
    args = parser.parse_args()
    jobs = collect(args.group)
    errors = {}
    with concurrent.futures.ThreadPoolExecutor(max_workers=args.workers) as pool:
        for index, (name, err) in enumerate(pool.map(lambda job: download(job, args.refresh), jobs.items()), 1):
            if err:
                errors[name] = err
            if index % 500 == 0:
                print(index, "/", len(jobs), "errors", len(errors), flush=True)
    (ROOT / f"{args.group}-errors.json").write_text(json.dumps(errors, indent=2))
    print(len(jobs) - len(errors), "/", len(jobs), args.group, flush=True)
    raise SystemExit(bool(errors))
