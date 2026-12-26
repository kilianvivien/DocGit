#!/usr/bin/env python3
"""Cut the Liberation 2 fonts down to the characters of European languages, for the PDF export.

    pip install fonttools
    python3 fonts/build.py /usr/share/fonts/truetype/liberation

The licence reserves the name Liberation, so the result has another one.
"""

import sys
from pathlib import Path

from fontTools import subset
from fontTools.ttLib import TTFont

RANGES = [
    (0x20, 0x7E), (0xA0, 0x24F), (0x2B0, 0x2FF), (0x370, 0x3FF), (0x400, 0x52F),
    (0x1E00, 0x1EFF), (0x2000, 0x206F), (0x2070, 0x209F), (0x20A0, 0x20BF),
    (0x2100, 0x214F), (0x2150, 0x218F), (0x2190, 0x21FF), (0x2200, 0x22FF),
    (0x25A0, 0x25FF), (0x2600, 0x26FF), (0xFB00, 0xFB06), (0xFFFD, 0xFFFD),
]  # fmt: skip


def main(folder: str) -> None:
    here = Path(__file__).parent
    for family, style in [
        *(("Serif", s) for s in ["Regular", "Bold", "Italic", "BoldItalic"]),
        *(("Sans", s) for s in ["Regular", "Bold", "Italic", "BoldItalic"]),
        ("Mono", "Regular"),
    ]:
        font = TTFont(Path(folder) / f"Liberation{family}-{style}.ttf", recalcTimestamp=False)
        options = subset.Options()
        options.hinting = False
        options.layout_features = []
        options.glyph_names = False
        options.notdef_outline = True
        options.name_IDs = [0, 1, 2, 4, 6, 13, 14]
        cut = subset.Subsetter(options)
        cut.populate(unicodes=[c for a, b in RANGES for c in range(a, b + 1)])
        cut.subset(font)
        for record in font["name"].names:
            if record.nameID in (1, 4):
                record.string = f"DocGit {family}" + (f" {style}" if record.nameID == 4 else "")
            elif record.nameID == 6:
                record.string = f"DocGit{family}-{style}"
        out = here / f"{family}-{style}.ttf"
        font.save(out)
        print(out.name, out.stat().st_size, len(font.getGlyphOrder()))


if __name__ == "__main__":
    main(sys.argv[1])
