"""Prepare local covers and FullApp import archives from the decoded marketplace."""
import argparse
import os
import json
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile

from PIL import Image, ImageOps
from metadata import details
from download import ROOT, media_path
import logic
import migrate


def identifier(value, fallback):
    return value.get("identifier", {}).get("key") or value.get("identifier", {}).get("name") or str(fallback)


def node_files(node, directory, files):
    key = node["key"]
    base = f"{directory}/id-{key}"
    files[base + ".yaml"] = {k: v for k, v in node.items() if k not in ("children", "triggerActions")}
    for i, trigger in enumerate(node.get("triggerActions", [])):
        files[f"{base}/trigger_actions/id-{i}.yaml"] = trigger
    slots = {}
    for name, refs in node.get("childPropertyMap", {}).items():
        for ref in [r.get("key") for r in refs.get("keyRefs", [])] + refs.get("legacyKeys", []):
            slots[ref] = name
    outline = {"key": key}
    for child in node.get("children", []):
        entry = node_files(child, directory, files)
        slot = slots.get(child["key"])
        if node.get("type") == "Scaffold" and not slot:
            # The Scaffold's other elements (FloatingActionButton, Drawer, EndDrawer) stay among its children.
            kinds = {"AppBar": "appBar", "FloatingActionButton": None, "Drawer": None, "EndDrawer": None}
            slot = kinds.get(child.get("type"), "body")
        if slot in ("body", "appBar", "header", "collapsed", "expanded", "front", "back", "content", "title") and slot not in outline:
            outline[slot] = entry
        else:
            outline.setdefault("children", []).append(entry)
    return outline


def library_refs(value, out):
    """The keys of the library widget classes a project uses (`componentClassKeyRef: {key, dependencyProjectId}`)."""
    if isinstance(value, dict):
        ref = value.get("componentClassKeyRef")
        if isinstance(ref, dict) and ref.get("dependencyProjectId") and ref.get("key"):
            out.add(ref["key"])
        for v in value.values():
            library_refs(v, out)
    elif isinstance(value, list):
        for v in value:
            library_refs(v, out)
    return out


def library_classes(data, libraries):
    """The components a project uses from its FlutterFlow libraries (dependencies.yaml), taken from the library's own
    project when the local marketplace has it (« Legacy - Part 1 » uses ToggleButton's Container_xbopai9m): the
    clone gets them as its own components, as FlutterFlow resolves them from the library. `libraries`: the decoded
    library projects by their name."""
    classes = data.setdefault("widgetClasses", {})
    wanted = library_refs(classes, set()) - set(classes) - {w.get("node", {}).get("key") for w in classes.values() if isinstance(w, dict)}
    added = {}
    for dep in data.get("dependencies") or []:
        library = libraries(dep.get("name"))
        for key, widget in ((library or {}).get("widgetClasses") or {}).items():
            root = (widget.get("node") or {}).get("key") or key
            if root in wanted and root not in added:
                added[root] = widget
    if added:
        classes.update(added)
        data.setdefault("componentKeys", []).extend(added)
        # With the library's custom code they draw with (ToggleButton's CustomRippleWidget) and its packages.
        code = data.setdefault("customCode", {})
        for dep in data.get("dependencies") or []:
            own = (libraries(dep.get("name")) or {}).get("customCode") or {}
            for field in ("customWidgets", "customActions", "customFunctions"):
                names = {(e.get("identifier") or {}).get("name") for e in code.get(field, [])}
                code.setdefault(field, []).extend(e for e in own.get(field, []) if (e.get("identifier") or {}).get("name") not in names)
            packages = code.setdefault("pubspecPackageInfo", {}).setdefault("pubspecDependencies", [])
            known = {p.get("name") for p in packages}
            packages.extend(p for p in (own.get("pubspecPackageInfo") or {}).get("pubspecDependencies", []) if p.get("name") not in known)
    # A reference to a component the clone now has is to its own.
    def local(value):
        if isinstance(value, dict):
            for k, v in value.items():
                if isinstance(v, dict) and v.get("key") in added and "dependencyProjectId" in v:
                    v.pop("dependencyProjectId")
                local(v)
        elif isinstance(value, list):
            for v in value:
                local(v)
    local(data)
    return data


LIBRARIES = {}


def library_by_name(name):
    """The decoded library project of the local marketplace named `name` (its project's name, as dependencies.yaml says)."""
    if not LIBRARIES:
        reports = json.loads((ROOT / "decode-report.json").read_text())
        sources = {s["id"]: s for s in json.loads((ROOT / "free-sources.json").read_text())}
        for key, report in reports.items():
            if sources.get(key, {}).get("type") == "LIBRARY" and report.get("name"):
                LIBRARIES.setdefault(report["name"], key)
        LIBRARIES.setdefault(None, None)
    key = LIBRARIES.get(name)
    return json.loads((ROOT / "decoded" / (key + ".json")).read_text()) if key else None


def project_files(data, item, schema, libraries=library_by_name):
    if schema == "FFProject" and data.get("dependencies"):
        data = library_classes(data, libraries)
    if schema == "FFWidgetClass":
        key = data["node"]["key"]
        pages = [key] if item.get("templateType") == "PAGE" else []
        data = {"name": item["name"], "widgetClasses": {key: data}, "pageKeys": pages}
    elif schema == "FFCustomCode":
        data = {"name": item["name"], "customCode": data}
    migration = migrate.Report()
    data = migrate.project(data, migration)
    added = logic.migrate(data)
    classes = data.get("widgetClasses", {})
    pages = data.get("pageKeys") or data.get("legacyPages") or []
    initial = data.get("initialPageKeyRef", {}).get("key")
    if not initial and pages:
        index = data.get("legacyInitialPageIndex", 0)
        initial = pages[index if 0 <= index < len(pages) else 0]
    if initial in classes:
        initial = classes[initial]["node"]["key"]
    details = {k: data[k] for k in ("name", "authPageInfo", "allAppNames", "routingSettings") if k in data}
    details["name"] = details.get("name") or item["name"]
    if initial:
        details["initialPageKeyRef"] = {"key": initial}
    files = {"app-details.yaml": details, "fullapp-marketplace.json": {"item": item["id"], "schema": schema},
             "fullapp-migration.json": migration.as_dict()}
    for ref, widget in classes.items():
        root = widget["node"]
        kind = "page" if ref in pages or root["key"] in pages or (root.get("type") == "Scaffold" and not data.get("componentKeys")) else "component"
        base = f"{kind}/id-{root['key']}"
        files[base + ".yaml"] = {k: v for k, v in widget.items() if k != "node"}
        tree = f"{base}/{kind}-widget-tree-outline"
        files[tree + ".yaml"] = {"node": node_files(root, tree + "/node", files)}

    theme = data.get("theme", {})
    code = data.get("customCode", {})
    backend = data.get("backend", {})
    state = data.get("appState", {})
    settings = data.get("appSettings", {})
    files.update({
        "theme.yaml": theme, "theme/color-scheme.yaml": theme.get("colorScheme"),
        "app-state.yaml": state, "app-constants.yaml": data.get("appConstants"),
        "authentication.yaml": data.get("authentication"), "nav-bar.yaml": data.get("navBar"),
        "dependencies.yaml": {"dependencies": data.get("dependencies", [])},
        "app-bar.yaml": data.get("defaultAppBar"), "storyboard.yaml": data.get("storyboard"),
        "custom-code-dependencies.yaml": code.get("pubspecPackageInfo"),
        "environment-settings.yaml": settings.get("environmentSettings"), "platforms.yaml": settings.get("platformSettings"),
        "permissions.yaml": settings.get("permissionsSettings"), "languages.yaml": settings.get("internationalizationSettings"),
        "push-notifications.yaml": settings.get("pushNotificationSettings"), "app-query-cache.yaml": state,
    })
    # The translations, one file a text as the export writes them (languages/translation/id-<key>.yaml).
    languages = dict(settings.get("internationalizationSettings") or {})
    for key, entry in (languages.pop("textTranslations", None) or {}).items():
        files[f"languages/translation/id-{key}.yaml"] = {k: v for k, v in entry.items() if k != "editMetadata"}
    files["languages.yaml"] = languages or None
    for field, folder, source in [("customFunctions", "custom-functions", "function-code.dart"),
                                  ("customActions", "custom-actions", "action-code.dart"),
                                  ("customWidgets", "custom-widgets", "widget-code.dart")]:
        for i, entry in enumerate(code.get(field, [])):
            base = f"{folder}/id-{identifier(entry, i)}"
            files[base + ".yaml"] = {k: v for k, v in entry.items() if k != "code"}
            files[base + "/" + source] = entry.get("code", "")
    for i, entry in enumerate(code.get("customFiles", {}).get("files", [])):
        files[f"custom-file/id-{entry.get('type', i)}.yaml"] = entry
    schema_config = backend.get("dataSchemaConfig", {})
    api = backend.get("apiConfig", {})
    for folder, entries in [("api-group", api.get("apiGroups")), ("api-endpoint", api.get("endpoints")),
                            ("data-structs", schema_config.get("dataStructs")), ("enums", schema_config.get("enums")),
                            ("app-action-components", state.get("actionComponentsConfig", {}).get("actionComponents")),
                            ("app_event", data.get("appEvents"))]:
        for i, entry in enumerate(entries or []):
            base = f"{folder}/id-{identifier(entry, i)}"
            files[base + ".yaml"] = entry
            if folder == "api-group":
                for j, endpoint in enumerate(entry.get("endpoints", [])):
                    files[f"{base}/api-group-endpoint/id-{identifier(endpoint, j)}.yaml"] = endpoint
    # The walkthroughs (App Settings › Walkthroughs), one file each.
    for i, entry in enumerate((data.get("walkthroughs") or {}).get("walkthroughs") or []):
        files[f"walkthrough/id-{identifier(entry, i)}.yaml"] = entry
    files.update(added)
    return {k: v for k, v in files.items() if v is not None}


def build_native(output=None):
    catalog = json.loads((ROOT / "catalog.json").read_text())
    sources = {s["id"]: s for s in json.loads((ROOT / "free-sources.json").read_text())}
    reports = json.loads((ROOT / "decode-report.json").read_text())
    output = Path(output or os.environ.get("FULLAPP_MARKETPLACE_OUT") or ROOT / "fullapp")
    output.mkdir(parents=True, exist_ok=True)
    entries = []
    for item in catalog["items"]:
        key = item["objectID"]
        cover = ROOT / media_path(item["cover_image_url"])
        thumb = output / (key + ".jpg")
        if not thumb.exists() or cover.stat().st_mtime > thumb.stat().st_mtime:
            with Image.open(cover) as image:
                image.thumbnail((360, 230))
                ImageOps.exif_transpose(image).convert("RGB").save(thumb.with_suffix(".tmp"), "JPEG", quality=83)
                thumb.with_suffix(".tmp").replace(thumb)
        source = sources.get(key)
        if source:
            decoded = ROOT / "decoded" / (key + ".json")
            files = project_files(json.loads(decoded.read_text()), source, reports[key]["schema"])
            archive = output / (key + ".zip")
            with ZipFile(archive.with_suffix(".tmp"), "w", compression=ZIP_DEFLATED, compresslevel=1) as z:
                for path, v in files.items():
                    z.writestr(path, v if isinstance(v, str) else json.dumps(v, ensure_ascii=False, separators=(",", ":")))
            archive.with_suffix(".tmp").replace(archive)
        urls = [item["cover_image_url"], *(item.get("gallery_image_urls") or []), *(item.get("screenshot_urls") or [])]
        images = [media_path(url) for url in dict.fromkeys(urls) if url]
        # Cover and gallery photos come first; the rest are the listing's screenshots.
        gallery = len([u for u in dict.fromkeys([item["cover_image_url"], *(item.get("gallery_image_urls") or [])]) if u])
        entries.append(dict(**details(item), tags=item.get("tags") or [], version=item.get("version"), images=images, gallery=gallery, instructions=item.get("usage_instructions") or "", id=key, name=item["name"], kind=item["type"], category=item.get("category") or "",
                            description=item.get("full_description") or item.get("description") or "", price=item.get("price_cents"), available=bool(source),
                            downloads=item.get("num_times_added") or 0))
    entries.sort(key=lambda x: (-x["downloads"], x["name"]))
    tmp = output / "catalog.tmp"
    tmp.write_text(json.dumps(entries, ensure_ascii=False))
    tmp.replace(output / "catalog.json")
    print(f"{len(entries)} native listings, {len(sources)} import archives")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", help="Folder for the archives, covers and catalog.json (default: $FULLAPP_MARKETPLACE_OUT, else marketplace-local/fullapp)")
    build_native(parser.parse_args().output)
