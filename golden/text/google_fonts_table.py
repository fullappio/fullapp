"""Generates src/text_engine/google_fonts.bin, the table of every family of the google_fonts package the export pins.

usage: python3 -I golden/text/google_fonts_table.py <pub cache>/hosted/pub.dev/google_fonts-6.3.3 src/text_engine/google_fonts.bin

The export accepts any family of `GoogleFonts.asMap()` (the theme's `GoogleFonts.<method>`, a Text's
`GoogleFonts.getFont(family)`), so the canvas needs them all: 1 700 families, 6 500 files. As Rust source that would be
≈ 850 KB; the binary form is ≈ 300 KB (the SHA-256 of each file is most of it and doesn't compress). Read by
src/text_engine/fonts.rs (`families()`).

Format (little endian): b"GFT1", u8 length + the package version, u16 family count, then per family: u8 length + the
family name of `asMap()` ("Inter Tight"), u8 length + the name the package registers ("InterTight"), u8 length + the
`GoogleFonts.<method>` ("interTight"), u8 file count, then per file: u8 weight / 100 (+ 0x80 if italic), u32 length,
32 bytes of SHA-256.

Each family's variants keep the package's own order: GoogleFonts picks the closest variant with a strict `<`, so on a
tie the first one of the map wins (google_fonts_base.dart `_closestMatch`).
"""
import re
import struct
import sys
from pathlib import Path

pkg = Path(sys.argv[1])
out = Path(sys.argv[2])
version = re.search(r"^version:\s*(\S+)", (pkg / "pubspec.yaml").read_text(), re.M).group(1)

# asMap(): the family names the export's `getFont` takes, with the method each maps to.
parts = (pkg / "lib/src/google_fonts_all_parts.g.dart").read_text()
as_map = re.search(r"asMap\(\) => const \{(.*?)\};", parts, re.S).group(1)
names = {method: name for name, method in re.findall(r"'([^']+)': Part\w+\.(\w+),", as_map)}

found = {}
for part in sorted((pkg / "lib/src/google_fonts_parts").glob("part_*.g.dart")):
    src = part.read_text()
    for m in re.finditer(r"static TextStyle (\w+)\(\{.*?final fonts = <GoogleFontsVariant, GoogleFontsFile>\{(.*?)\};"
                         r".*?fontFamily: '([^']+)'", src, re.S):
        method, body, api_family = m.groups()
        if method not in names:
            continue
        variants = re.findall(r"FontWeight\.w(\d)00,\s*fontStyle: FontStyle\.(normal|italic),\s*\):\s*"
                              r"GoogleFontsFile\(\s*'([0-9a-f]{64})',\s*(\d+),", body)
        assert variants, method
        found[method] = (names[method], api_family, variants)
missing = sorted(set(names) - set(found))
assert not missing, missing


def text(s):
    b = s.encode()
    assert len(b) < 256, s
    return bytes([len(b)]) + b


blob = bytearray(b"GFT1") + text(version) + struct.pack("<H", len(found))
files = 0
for method in sorted(found, key=lambda m: found[m][0]):
    name, api_family, variants = found[method]
    blob += text(name) + text(api_family) + text(method) + bytes([len(variants)])
    for w, style, h, n in variants:
        blob += bytes([int(w) | (0x80 if style == "italic" else 0)]) + struct.pack("<I", int(n)) + bytes.fromhex(h)
        files += 1
out.write_bytes(bytes(blob))
print(f"{out}: google_fonts {version}, {len(found)} families, {files} files, {len(blob)} bytes", file=sys.stderr)
