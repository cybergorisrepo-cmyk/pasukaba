"""Pasukaba app icon: the KoolHippo hippo smiling inside a passport-photo card,
with blue crop corners, a little passport booklet behind it, on a sky-blue tile.
Original vector artwork made in code (no stock art, no government emblems).
Copyright (c) 2026 KoolHippo LLC. All rights reserved (the icon art is NOT covered by
the source-code license; see BRAND-NOTICE.md).

    KH_FONTS=core/assets/fonts python3 tools/icon/icon_pasukaba.py OUTDIR
"""
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import kh_icons as icons
from kh_icons import tile, hippo, sparkles, svg, OUT

BLUE = "#2f6fd6"
NAVY = "#1d3f8a"
GOLD = "#ffd36e"


def booklet(cx, cy, w, rot):
    h = w * 1.36
    x0, y0 = cx - w / 2, cy - h / 2
    r = w * 0.08
    # A plain booklet with a simple globe doodle: no real country's emblem or wording.
    return (f'<g transform="rotate({rot} {cx} {cy})">'
            f'<rect x="{x0-12}" y="{y0-12}" width="{w+24}" height="{h+24}" rx="{r+12}" fill="#fff"/>'
            f'<rect x="{x0}" y="{y0}" width="{w}" height="{h}" rx="{r}" fill="{NAVY}" stroke="{OUT}" stroke-width="{w*0.035}"/>'
            f'<circle cx="{cx}" cy="{cy - h*0.12}" r="{w*0.2}" fill="none" stroke="{GOLD}" stroke-width="{w*0.035}"/>'
            f'<ellipse cx="{cx}" cy="{cy - h*0.12}" rx="{w*0.09}" ry="{w*0.2}" fill="none" stroke="{GOLD}" stroke-width="{w*0.028}"/>'
            f'<path d="M{cx-w*0.2},{cy-h*0.12} H{cx+w*0.2}" stroke="{GOLD}" stroke-width="{w*0.028}"/>'
            f'<rect x="{cx-w*0.24}" y="{cy+h*0.16}" width="{w*0.48}" height="{w*0.05}" rx="{w*0.025}" fill="{GOLD}"/>'
            f'<rect x="{cx-w*0.16}" y="{cy+h*0.24}" width="{w*0.32}" height="{w*0.04}" rx="{w*0.02}" fill="{GOLD}" opacity=".7"/>'
            '</g>')


def corners(x0, y0, w, h, L, sw, c):
    p = (f'M{x0},{y0+L} V{y0} H{x0+L} M{x0+w-L},{y0} H{x0+w} V{y0+L} '
         f'M{x0+w},{y0+h-L} V{y0+h} H{x0+w-L} M{x0+L},{y0+h} H{x0} V{y0+h-L}')
    return (f'<path d="{p}" fill="none" stroke="#fff" stroke-width="{sw+14}" stroke-linecap="round" stroke-linejoin="round"/>'
            f'<path d="{p}" fill="none" stroke="{c}" stroke-width="{sw}" stroke-linecap="round" stroke-linejoin="round"/>')


def photo_card(cx, cy, w, small=False):
    h = w * 1.12
    x0, y0 = cx - w / 2, cy - h / 2
    pad = w * 0.07
    px, py, pw, ph = x0 + pad, y0 + pad, w - 2 * pad, h - 2 * pad
    b = (f'<rect x="{x0-14}" y="{y0-14}" width="{w+28}" height="{h+28}" rx="{w*0.09+14}" fill="#fff"/>'
         f'<rect x="{x0}" y="{y0+14}" width="{w}" height="{h}" rx="{w*0.09}" fill="#9ec3f5"/>'
         f'<rect x="{x0}" y="{y0}" width="{w}" height="{h}" rx="{w*0.09}" fill="#fff" stroke="{OUT}" stroke-width="{w*0.03}"/>'
         f'<clipPath id="pc"><rect x="{px}" y="{py}" width="{pw}" height="{ph}" rx="{w*0.04}"/></clipPath>'
         f'<rect x="{px}" y="{py}" width="{pw}" height="{ph}" rx="{w*0.04}" fill="#eef5ff"/>'
         f'<g clip-path="url(#pc)">'
         # shoulders: a little blue sweater
         f'<ellipse cx="{cx}" cy="{py+ph*1.02}" rx="{pw*0.42}" ry="{ph*0.24}" fill="{BLUE}" stroke="{OUT}" stroke-width="{w*0.025}"/>'
         f'{hippo(cx, py + ph*0.47, pw/58 if not small else pw/52, "happy" if small else "open", "smile", small=small)}'
         '</g>')
    if not small:
        L = w * 0.16
        b += corners(px - w * 0.11, py - w * 0.11, pw + w * 0.22, ph + w * 0.22, L, w * 0.04, BLUE)
    return b


def pasukaba(small=False):
    b = tile("#cfe6ff", BLUE, "".join(f'<circle cx="{x}" cy="{y}" r="{r}" fill="#fff" opacity=".16"/>'
                                      for x, y, r in [(150, 860, 110), (900, 160, 120)]))
    if small:
        return svg(b + photo_card(512, 520, 640, small=True))
    b += booklet(735, 620, 300, 12)
    b += photo_card(470, 500, 520)
    b += sparkles([(820, 220, 56, "#fff"), (180, 230, 34, "#fff"), (860, 860, 30, GOLD)])
    return svg(b)


icons.APPS["pasukaba"] = ("Pasukaba", pasukaba)

if __name__ == "__main__":
    import kh_build_all as kb
    kb.APPS["pasukaba"] = ("Pasukaba", "passport photo maker", "#2f6fd6", {kb.D, kb.A})
    kb.CATS["pasukaba"] = "Graphics;Photography;"
    kb.OUT = sys.argv[1] if len(sys.argv) > 1 else "/tmp/pasukaba-icons"
    kb.build("pasukaba")
    print("built", kb.OUT)
