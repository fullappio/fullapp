"""Build a file:// compatible gallery and verify downloaded templates."""
import hashlib
import json
from collections import Counter
from pathlib import Path

from metadata import details
from download import ROOT, media_path


def read(name):
    return json.loads((ROOT / name).read_text())


def local_image(url):
    if not url:
        return None
    path = media_path(url)
    return path if (ROOT / path).is_file() else None


def build():
    catalog = read("catalog.json")
    sources = {item["id"]: item for item in read("free-sources.json")}
    decoded = read("decode-report.json")
    prices = read("visible-prices.json") if (ROOT / "visible-prices.json").exists() else {}
    labels = prices.get("labelById", {}) if prices.get("catalogReadTime") == catalog["fetchedAt"] else {}
    if read("sources-errors.json"):
        raise ValueError("Resolve failed template downloads before publishing the gallery")
    index = []
    manifest = {}
    seen = set()
    missing_media = set()
    for h in catalog["items"]:
        key = h["objectID"]
        if key in seen:
            raise ValueError("Duplicate listing " + key)
        seen.add(key)
        source = key in sources
        if source:
            binary = (ROOT / "templates" / (key + ".pbtxt")).read_bytes()
            if not binary or "schema" not in decoded[key]:
                raise ValueError("Template verification failed: " + key)
            decoded_file = ROOT / "decoded" / (key + ".json")
            if not json.loads(decoded_file.read_text()):
                raise ValueError("Empty decoded source: " + key)
            manifest[key] = {"bytes":len(binary), "sha256":hashlib.sha256(binary).hexdigest(),
                             "schema":decoded[key]["schema"]}
        urls = list(dict.fromkeys(u for u in [h.get("cover_image_url"), *(h.get("gallery_image_urls") or []),
                                                *(h.get("screenshot_urls") or [])] if u))
        paths = []
        for url in urls:
            path = local_image(url)
            if path:
                paths.append(path)
            else:
                missing_media.add(url)
        index.append(dict(**details(h), id=key, name=h["name"], kind=h["type"], category=h.get("category") or "",
                          price=h.get("price_cents"), confirmedFree=labels.get(key) == "Free", images=paths, source=source,
                          description=h.get("full_description") or h.get("description") or "",
                          usage=h.get("usage_instructions") or "", tags=h.get("tags") or [],
                          downloads=h.get("num_times_added") or 0, version=h.get("version"),
                          schema=decoded[key]["schema"] if source else ""))
    if len(seen) != catalog["expected"] or sources.keys() != manifest.keys():
        raise ValueError("Snapshot totals differ")
    if missing_media:
        raise ValueError(f"Missing {len(missing_media)} catalogue images. Resume the media download.")
    index.sort(key=lambda h: (-h["downloads"], h["name"]))
    (ROOT / "data.js").write_text("window.marketItems=" + json.dumps(index,ensure_ascii=False) + ";")
    (ROOT / "checksums.json").write_text(json.dumps(manifest, indent=2))
    print(len(index), "listings,", len(manifest), "verified templates,", len(missing_media), "missing images")
    print(dict(Counter(x["kind"] for x in index if x["source"])))


if __name__ == "__main__":
    build()
