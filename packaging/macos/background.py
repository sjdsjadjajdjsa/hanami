"""Draws the disk image window's background: python3 packaging/macos/background.py > background.svg

Needs fonttools, like the README cards (it uses docs/art.py). The release
uses the PNGs made from it, background.png (660 x 440) and
background@2x.png; see packaging/README.md for the command that renders them.

dmg-settings.py puts the two icons at the centres used here. Finder writes
each icon's name under it in black on a picture background, Dark Mode
included (seen on macOS 26), so the names sit on light pills.
"""

import math
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "docs"))

from art import LOOKS, text, width_of  # noqa: E402
from banner import PETAL_D  # noqa: E402

# Everything sits in the top 400 points; the rest is plum, so a window a
# little taller than that (title bars differ between macOS versions) never
# shows an edge.
W, H = 660, 440
APP, APPLICATIONS, ICONS_Y = 170, 490, 196
# Finder centres the name under a 112 px icon about 74 px below the icon's
# centre (measured on macOS 26); the pill is centred on that.
LABEL_Y, LABEL_W, LABEL_H = ICONS_Y + 62, 124, 24
# 15.8:1 with Finder's black names.
PILL = "#ecdbe3"

c = LOOKS["dark"]


def petal(x, y, scale, rot, opacity, soft=False):
    blur = ' filter="url(#soft)"' if soft else ""
    return (f'<path transform="translate({x} {y}) rotate({rot}) scale({scale})" d="{PETAL_D}" '
            f'fill="{c["petal"]}" fill-opacity="{opacity}"{blur}/>')


# Big out-of-focus petals near the edges, small sharp ones between them.
petals = [
    petal(30, 40, 1.5, -28, 0.16, soft=True), petal(640, 70, 1.7, 36, 0.14, soft=True),
    petal(620, 330, 1.3, -40, 0.12, soft=True), petal(22, 300, 1.4, 22, 0.12, soft=True),
    petal(108, 70, 0.5, 18, 0.34), petal(560, 34, 0.42, -24, 0.3), petal(590, 214, 0.46, 52, 0.26),
    petal(64, 196, 0.4, -36, 0.24), petal(330, 300, 0.36, 30, 0.2),
]

# The arrow: one curve from the app to Applications that fades in, then a
# rounded head along the curve's end.
start, bend, end = (262, 194), (330, 150), (390, 184)
dx, dy = end[0] - bend[0], end[1] - bend[1]
angle = math.degrees(math.atan2(dy, dx))
length = math.hypot(dx, dy)
tip = (end[0] + dx / length * 10, end[1] + dy / length * 10)
arrow = [
    f'<path d="M {start[0]} {start[1]} Q {bend[0]} {bend[1]} {end[0]} {end[1]}" stroke="url(#trail)" '
    f'stroke-width="3.5" stroke-linecap="round" fill="none"/>',
    f'<path transform="translate({tip[0]:.1f} {tip[1]:.1f}) rotate({angle:.1f})" '
    f'd="M 2 0 Q 2 1.6 0.4 2.4 L -12 8.6 Q -15.6 10.2 -14.4 6.6 L -12 0 L -14.4 -6.6 Q -15.6 -10.2 -12 -8.6 '
    f'L 0.4 -2.4 Q 2 -1.6 2 0 Z" fill="{c["accent"]}"/>',
]

# The first-start steps, in a card at the bottom.
CARD_X, CARD_Y, CARD_W, CARD_H = 64, 318, W - 128, 62
steps = ["System Settings", "Privacy & Security", "Open Anyway"]
step_font, step_size, sep_gap = "Inter-Medium.ttf", 12.5, 22
x = CARD_X + 62
step_parts = []
for i, step in enumerate(steps):
    colour = c["accent"] if i == len(steps) - 1 else c["text"]
    step_parts.append(text(step_font, step, step_size, x, CARD_Y + 45, colour)[0])
    x += width_of(step_font, step, step_size)
    if i < len(steps) - 1:
        # A small chevron between steps.
        cx, cy = x + sep_gap / 2, CARD_Y + 40.5
        step_parts.append(f'<path d="M {cx - 2} {cy - 4} L {cx + 2} {cy} L {cx - 2} {cy + 4}" stroke="{c["muted"]}" '
                          f'stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" fill="none"/>')
        x += sep_gap

badge_y = CARD_Y + CARD_H / 2
title, title_w = text("Inter-SemiBold.ttf", "First time opening it?", 13.5, CARD_X + 62, CARD_Y + 25, c["text"])
card = [
    f'<rect x="{CARD_X}" y="{CARD_Y}" width="{CARD_W}" height="{CARD_H}" rx="16" fill="#ffffff" fill-opacity="0.045" '
    f'stroke="#ffffff" stroke-opacity="0.09"/>',
    # An "i" badge.
    f'<circle cx="{CARD_X + 32}" cy="{badge_y}" r="13" fill="{c["accent"]}" fill-opacity="0.16"/>',
    f'<circle cx="{CARD_X + 32}" cy="{badge_y - 5}" r="1.7" fill="{c["accent"]}"/>',
    f'<rect x="{CARD_X + 30.6}" y="{badge_y - 1.5}" width="2.8" height="8.5" rx="1.4" fill="{c["accent"]}"/>',
    title,
    text("Inter-Regular.ttf", "If macOS can't check Hanami, go to", 12.5, CARD_X + 62 + title_w + 7, CARD_Y + 25,
         c["muted"])[0],
    *step_parts,
]

parts = [
    f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {W} {H}" width="{W}" height="{H}">',
    "<defs>",
    '<linearGradient id="base" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#1e1925"/>'
    '<stop offset="1" stop-color="#131017"/></linearGradient>',
    f'<radialGradient id="glow" cx="0.5" cy="0" r="0.7"><stop offset="0" stop-color="{c["accent"]}" '
    f'stop-opacity="0.2"/><stop offset="1" stop-color="{c["accent"]}" stop-opacity="0"/></radialGradient>',
    f'<radialGradient id="well"><stop offset="0" stop-color="{c["accent"]}" stop-opacity="0.13"/>'
    f'<stop offset="0.6" stop-color="{c["accent"]}" stop-opacity="0.04"/>'
    f'<stop offset="1" stop-color="{c["accent"]}" stop-opacity="0"/></radialGradient>',
    f'<linearGradient id="trail" gradientUnits="userSpaceOnUse" x1="{start[0]}" y1="0" x2="{end[0]}" y2="0">'
    f'<stop offset="0" stop-color="{c["accent"]}" stop-opacity="0.15"/>'
    f'<stop offset="1" stop-color="{c["accent"]}" stop-opacity="1"/></linearGradient>',
    '<filter id="soft" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="2.4"/></filter>',
    "</defs>",
    f'<rect width="{W}" height="{H}" fill="url(#base)"/>',
    f'<rect width="{W}" height="{H}" fill="url(#glow)"/>',
    *petals,
    *(f'<circle cx="{x}" cy="{ICONS_Y}" r="92" fill="url(#well)"/>' for x in (APP, APPLICATIONS)),
    text("Inter-SemiBold.ttf", "Drag Hanami to Applications", 26, W / 2, 72, c["text"], anchor="middle",
         tracking=-0.02)[0],
    text("Inter-Regular.ttf", "Then open it from there. It lives in your menu bar as a sakura.", 14, W / 2, 99,
         c["muted"], anchor="middle")[0],
    *arrow,
    *(
        f'<rect x="{x - LABEL_W / 2}" y="{LABEL_Y}" width="{LABEL_W}" height="{LABEL_H}" rx="{LABEL_H / 2}" '
        f'fill="{PILL}"/>'
        for x in (APP, APPLICATIONS)
    ),
    *card,
    "</svg>\n",
]

sys.stdout.write("\n".join(parts))
