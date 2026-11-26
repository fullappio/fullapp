"""Learn the field numbers of the widget properties (`props`) of FlutterFlow's proto, for `migrate.py`.

The old templates bind a property to a variable with `props.legacyOverrides: [{tagPath: [2, 1], variable}]`, the
path given in proto field numbers (2 = text, then 1 = legacyText). The proto itself isn't available, but each
template exists twice: `templates/<id>.pbtxt` (binary protobuf) and `decoded/<id>.json` (its proto3 JSON). Both
write the fields set in the order of their numbers, so walking them side by side names every number seen.

Writes `legacy_tags.json`: {"props.text": {"1": "legacyText", …}, …} for the messages under `props`.
"""
import json
import sys
from collections import Counter, defaultdict
from pathlib import Path

from download import ROOT

OUT = Path(__file__).with_name("legacy_tags.json")
# Fields never set in any template, deduced from their neighbours (the modern field beside them, or the same
# message elsewhere): the overrides pointing at them are rare (19 of 5 582 in the 629 templates).
GUESSED = {
    "props.mediaDisplay": {"1": "legacyPath"},
    "props.calendar": {"12": "legacyInitialDate"},
    "props.dropDown.disabled": {"1": "legacyDisabled", "2": "disabledValue"},
    "props.webView": {"7": "urlValue"},
}


def varint(b, i):
    result = shift = 0
    while True:
        x = b[i]
        i += 1
        result |= (x & 0x7F) << shift
        shift += 7
        if x < 0x80:
            return result, i


def parse(b):
    """The fields of a protobuf message as (number, wire type, value), or None when `b` isn't one."""
    out, i, n = [], 0, len(b)
    try:
        while i < n:
            key, i = varint(b, i)
            tag, wire = key >> 3, key & 7
            if tag == 0:
                return None
            if wire == 0:
                value, i = varint(b, i)
            elif wire == 1:
                value, i = b[i:i + 8], i + 8
            elif wire == 5:
                value, i = b[i:i + 4], i + 4
            elif wire == 2:
                length, i = varint(b, i)
                value, i = b[i:i + length], i + length
            else:
                return None
            if i > n:
                return None
            out.append((tag, wire, value))
        return out
    except IndexError:
        return None


def groups(fields):
    out = []
    for tag, wire, value in fields:
        if out and out[-1][0] == tag:
            out[-1][1].append((wire, value))
        else:
            out.append((tag, [(wire, value)]))
    return out


def learn(table, stats, obj, data, ctx):
    fields = parse(data)
    if fields is None:
        stats["unparsed"] += 1
        return
    grouped = groups(fields)
    if len(grouped) != len(obj):
        stats["mismatched"] += 1
        return
    stats["aligned"] += 1
    for (tag, entries), name in zip(grouped, obj):
        sub = "props" if name == "props" else (f"{ctx}.{name}" if ctx else None)
        if ctx is not None:
            table[ctx][tag][name] += 1
        value = obj[name]
        if isinstance(value, dict):
            first = parse(entries[0][1]) if entries[0][0] == 2 else None
            is_map = len(entries) > 1 or (len(value) == 1 and first and first[0][0] == 1 and first[0][2] == next(iter(value)).encode())
            if is_map:
                # A map: entries {1: key, 2: value}; nothing under it is named from `props`.
                for wire, entry in entries:
                    f = parse(entry) if wire == 2 else None
                    if not f or f[0][0] != 1 or not isinstance(f[0][2], bytes):
                        continue
                    key = f[0][2].decode("utf8", "replace")
                    inner = [x for x in f if x[0] == 2 and x[1] == 2]
                    if key in value and inner and isinstance(value[key], dict):
                        learn(table, stats, value[key], inner[0][2], None)
            elif entries[0][0] == 2:
                learn(table, stats, value, entries[0][1], sub)
        elif isinstance(value, list) and value and isinstance(value[0], dict) and len(entries) == len(value):
            for (wire, entry), item in zip(entries, value):
                if wire == 2:
                    learn(table, stats, item, entry, sub)


def main():
    table = defaultdict(lambda: defaultdict(Counter))
    stats = Counter()
    for decoded in sorted((ROOT / "decoded").glob("*.json")):
        source = ROOT / "templates" / (decoded.stem + ".pbtxt")
        if source.is_file():
            learn(table, stats, json.loads(decoded.read_text()), source.read_bytes(), "")
    out, conflicts = {}, 0
    for ctx, tags in table.items():
        # The messages a tagPath can reach: under props, outside the values bound to variables.
        if not ctx.startswith("props") or ctx.count(".") > 5 or any(p in ctx for p in ("variable", "legacyOverrides", "functionCall")):
            continue
        out[ctx] = {str(t): c.most_common(1)[0][0] for t, c in sorted(tags.items())}
        conflicts += sum(len(c) > 1 for c in tags.values())
    for ctx, guessed in GUESSED.items():
        for tag, name in guessed.items():
            out.setdefault(ctx, {}).setdefault(tag, name)
    OUT.write_text(json.dumps(out, sort_keys=True, separators=(",", ":")) + "\n")
    print(f"{dict(stats)}; {len(out)} messages, {conflicts} conflicting numbers -> {OUT}")
    return 1 if conflicts else 0


if __name__ == "__main__":
    sys.exit(main())
