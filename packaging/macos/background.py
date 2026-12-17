"""Draws the disk image window's background: python3 packaging/macos/background.py > background.svg

Needs fonttools, like the README cards (it uses docs/art.py). The release
uses the PNGs made from it, background.png (660 x 440) and
background@2x.png; see packaging/README.md for the command that renders them.

dmg-settings.py puts the two icons at the centres used here. Finder writes
each icon's name under it, black in light mode and white in dark mode, so
the name sits on a pill that both read on.
"""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "docs"))

from art import LOOKS, text  # noqa: E402
from banner import PETAL_D  # noqa: E402

# Everything sits in the top 400 points; the rest is plum, so a window a
# little taller than that (title bars differ between macOS versions) never
# shows an edge.
W, H = 660, 440
APP, APPLICATIONS, ICONS_Y = 170, 490, 196
# Finder centres the name under a 112 px icon about 74 px below the icon's
# centre (measured on macOS 26); the pill is centred on that.
LABEL_Y, LABEL_W, LABEL_H = ICONS_Y + 62, 124, 24
# 4.7:1 with black text and 4.5:1 with white.
PILL = "#8a6f81"

c = LOOKS["dark"]

petals = [
    (36, 46, 0.7, -28, 0.32), (618, 58, 0.8, 36, 0.34), (612, 300, 0.62, -34, 0.26),
    (50, 292, 0.72, 22, 0.26), (26, 196, 0.5, 44, 0.2), (300, 26, 0.5, -12, 0.18),
]

parts = [
    f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {W} {H}" width="{W}" height="{H}">',
    f'<defs><radialGradient id="glow" cx="0.5" cy="0" r="0.75"><stop offset="0" stop-color="{c["accent"]}" '
    f'stop-opacity="0.14"/><stop offset="1" stop-color="{c["accent"]}" stop-opacity="0"/></radialGradient></defs>',
    f'<rect width="{W}" height="{H}" fill="{c["bg"]}"/>',
    f'<rect width="{W}" height="{H}" fill="url(#glow)"/>',
    *(
        f'<path transform="translate({x} {y}) rotate({rot}) scale({sc})" d="{PETAL_D}" fill="{c["petal"]}" '
        f'fill-opacity="{op}"/>'
        for x, y, sc, rot, op in petals
    ),
    text("Inter-SemiBold.ttf", "Drag Hanami to Applications", 24, W / 2, 74, c["text"], anchor="middle",
         tracking=-0.02)[0],
    text("Inter-Regular.ttf", "Then open it there. It lives in the menu bar, as a sakura.", 14, W / 2, 100,
         c["muted"], anchor="middle")[0],
    # The arrow from the app to Applications.
    f'<path d="M {APP + 84} {ICONS_Y} H {APPLICATIONS - 84}" stroke="{c["accent"]}" stroke-width="4" '
    f'stroke-linecap="round" stroke-dasharray="1 12" fill="none"/>',
    f'<path d="M {APPLICATIONS - 98} {ICONS_Y - 12} L {APPLICATIONS - 84} {ICONS_Y} L {APPLICATIONS - 98} '
    f'{ICONS_Y + 12}" stroke="{c["accent"]}" stroke-width="4" stroke-linecap="round" stroke-linejoin="round" '
    f'fill="none"/>',
    *(
        f'<rect x="{x - LABEL_W / 2}" y="{LABEL_Y}" width="{LABEL_W}" height="{LABEL_H}" rx="{LABEL_H / 2}" '
        f'fill="{PILL}"/>'
        for x in (APP, APPLICATIONS)
    ),
    f'<rect x="40" y="328" width="{W - 80}" height="1" fill="{c["line"]}" fill-opacity="0.09"/>',
    text("Inter-Medium.ttf", "Opening it the first time", 13, W / 2, 355, c["text"], anchor="middle")[0],
    text("Inter-Regular.ttf", "If macOS says it can't check Hanami: System Settings, Privacy & Security, Open Anyway.",
         12, W / 2, 376, c["muted"], anchor="middle")[0],
    "</svg>\n",
]

sys.stdout.write("\n".join(parts))
