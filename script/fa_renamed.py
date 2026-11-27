#!/usr/bin/env python3
"""Les icônes renommées de font_awesome_flutter (PLAN_CODE_PROPRE.md, phase 6) -> module/build/core/src/render/fa_renamed.rs.

    script/fa_renamed.py [<dossier du paquet>]   (défaut : ~/.pub-cache/hosted/pub.dev/font_awesome_flutter-11.0.0)

Le paquet garde un ancien nom comme alias déprécié du nouveau (`@Deprecated('Use "solidFileLines" instead.')
static const FaIconData solidFileAlt = solidFileLines;`) : même glyphe. L'export écrit le nouveau nom
(icon_picker::dart), sans quoi `flutter analyze` relève `deprecated_member_use`.
"""
import re
import sys
from pathlib import Path

pkg = Path(sys.argv[1] if len(sys.argv) > 1 else Path.home() / ".pub-cache/hosted/pub.dev/font_awesome_flutter-11.0.0")
text = (pkg / "lib/font_awesome_flutter.dart").read_text()
pairs = sorted(set(re.findall(r"@Deprecated\('Use \"(\w+)\" instead\.'\)\s*static const FaIconData (\w+) = \1;", text)), key=lambda p: p[1])
rows = "\n".join(f'    ("{old}", "{new}"),' for new, old in pairs)
out = f"""//! The icons font_awesome_flutter 11.0.0 renamed: (old name, new name), sorted by the old one. The old name is a
//! deprecated alias of the new one (the same glyph). Written by script/fa_renamed.py; don't edit.

pub const RENAMED: &[(&str, &str)] = &[
{rows}
];

/// The name font_awesome_flutter gives an icon now (`solidFileAlt` → `solidFileLines`); the name itself otherwise.
pub fn current(name: &str) -> &str {{
    RENAMED.binary_search_by(|(old, _)| (*old).cmp(name)).map_or(name, |i| RENAMED[i].1)
}}
"""
Path(__file__).resolve().parents[1].joinpath("module/build/core/src/render/fa_renamed.rs").write_text(out)
print(len(pairs), "renamed icons")
