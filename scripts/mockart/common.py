"""Shared SVG helpers and the stylised portrait builder for mock artwork."""
from __future__ import annotations

import os

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
OUT = os.path.join(ROOT, "assets", "mock")
os.makedirs(OUT, exist_ok=True)

MANIFEST: list[tuple[str, int, int]] = []


def _stops(stops):
    out = []
    for s in stops:
        off, col = s[0], s[1]
        op = s[2] if len(s) > 2 else 1
        out.append(f'<stop offset="{off}" stop-color="{col}" stop-opacity="{op}"/>')
    return "".join(out)


def lin(gid, x1, y1, x2, y2, stops, user=False):
    units = ' gradientUnits="userSpaceOnUse"' if user else ""
    return (f'<linearGradient id="{gid}" x1="{x1}" y1="{y1}" x2="{x2}" y2="{y2}"{units}>'
            f'{_stops(stops)}</linearGradient>')


def rad(gid, cx, cy, r, stops, user=False):
    units = ' gradientUnits="userSpaceOnUse"' if user else ""
    return (f'<radialGradient id="{gid}" cx="{cx}" cy="{cy}" r="{r}"{units}>'
            f'{_stops(stops)}</radialGradient>')


def dot(x, y, r, fill, op=1.0, extra=""):
    o = f' opacity="{op:.2f}"' if op != 1 else ""
    return f'<circle cx="{x:.1f}" cy="{y:.1f}" r="{r:.1f}" fill="{fill}"{o} {extra}/>'


def write(key, w, h, defs, body):
    svg = (f'<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" '
           f'viewBox="0 0 {w} {h}">\n<defs>{defs}</defs>\n{body}\n</svg>\n')
    with open(os.path.join(OUT, key + ".svg"), "w", encoding="utf-8") as f:
        f.write(svg)
    MANIFEST.append((key, w, h))


def mix(c1, c2, t):
    a = [int(c1[i:i + 2], 16) for i in (1, 3, 5)]
    b = [int(c2[i:i + 2], 16) for i in (1, 3, 5)]
    return "#" + "".join(f"{round(x + (y - x) * t):02x}" for x, y in zip(a, b))


def person(cx, cy, s, p, prefix):
    """Draw a stylised editorial bust in local coords (face centre 0,0).

    p keys: skin, skin_shadow, hair, hair_hi, outfit, outfit_dark, shirt,
            style (long|bob|short|bun|beanie), lips, beanie, beanie_cuff,
            scarf, scarf_dark, glasses, rim, buttons, turtleneck
    """
    d = []
    skin, shadow = p["skin"], p["skin_shadow"]
    hair, hair_hi = p["hair"], p["hair_hi"]
    outfit, outfit_dark = p["outfit"], p["outfit_dark"]
    style = p.get("style", "long")
    d.append(lin(f"{prefix}skin", 0, 0, 1, 1, [(0, mix(skin, "#ffffff", 0.22)), (0.55, skin), (1, shadow)]))
    d.append(lin(f"{prefix}outfit", 0.1, 0, 0.9, 1, [(0, mix(outfit, "#ffffff", 0.12)), (0.5, outfit), (1, outfit_dark)]))
    d.append(lin(f"{prefix}hair", 0, 0, 0.6, 1, [(0, hair_hi), (0.45, hair), (1, mix(hair, "#000000", 0.35))]))
    d.append(rad(f"{prefix}blush", 0.5, 0.5, 0.5, [(0, "#e8896c", 0.55), (1, "#e8896c", 0)]))
    defs = "".join(d)

    g = []
    # ---- back hair ----
    if style == "long":
        g.append(f'<path d="M -118 -46 C -138 40 -132 190 -108 318 L 108 318 C 132 190 138 40 118 -46 Z" fill="url(#{prefix}hair)"/>')
        g.append(f'<path d="M -108 -30 C -120 90 -110 210 -92 300 L -70 300 C -86 200 -96 90 -84 -20 Z" fill="{hair_hi}" opacity="0.25"/>')
    elif style == "bob":
        g.append(f'<path d="M -112 -50 C -132 20 -124 104 -96 148 C -60 120 -50 108 -44 82 L 44 82 C 50 108 60 120 96 148 C 124 104 132 20 112 -50 Z" fill="url(#{prefix}hair)"/>')
    elif style == "bun":
        g.append(f'<circle cx="0" cy="-118" r="44" fill="url(#{prefix}hair)"/>')
        g.append(f'<path d="M -58 -130 C -30 -152 30 -152 58 -130" stroke="{hair_hi}" stroke-width="4" fill="none" opacity="0.45" stroke-linecap="round"/>')
        g.append(f'<path d="M -106 -40 C -122 20 -118 80 -100 122 L 100 122 C 118 80 122 20 106 -40 Z" fill="url(#{prefix}hair)"/>')
    elif style == "short":
        g.append(f'<path d="M -100 -50 C -112 -12 -104 26 -92 52 L 92 52 C 104 26 112 -12 100 -50 Z" fill="url(#{prefix}hair)"/>')
    # ---- neck ----
    g.append(f'<path d="M -34 64 L 34 64 L 42 140 C 22 158 -22 158 -42 140 Z" fill="{shadow}"/>')
    g.append(f'<path d="M -30 74 L 30 74 L 32 108 C 14 118 -14 118 -32 108 Z" fill="{skin}" opacity="0.65"/>')
    # ---- shoulders / torso ----
    g.append(f'<path d="M -268 600 C -256 430 -178 312 -78 270 L -42 196 C -26 228 26 228 42 196 L 78 270 C 178 312 256 430 268 600 Z" fill="url(#{prefix}outfit)"/>')
    # garment seams
    g.append(f'<path d="M -78 270 C -96 340 -92 420 -72 520" stroke="{outfit_dark}" stroke-width="3" fill="none" opacity="0.55"/>')
    g.append(f'<path d="M 78 270 C 96 340 92 420 72 520" stroke="{outfit_dark}" stroke-width="3" fill="none" opacity="0.55"/>')
    if p.get("turtleneck"):
        g.append(f'<path d="M -46 188 C -20 214 20 214 46 188 L 58 250 C 24 282 -24 282 -58 250 Z" fill="{p["shirt"]}"/>')
        g.append(f'<path d="M -42 222 C -14 240 14 240 42 222" stroke="{outfit_dark}" stroke-width="3" fill="none" opacity="0.45"/>')
    else:
        g.append(f'<path d="M -42 196 L 0 318 L 42 196 C 22 226 -22 226 -42 196 Z" fill="{p.get("shirt", "#f2ece0")}"/>')
        g.append(f'<path d="M -42 196 L -78 270 L -28 332 L 0 318 Z" fill="{mix(outfit, "#ffffff", 0.08)}"/>')
        g.append(f'<path d="M 42 196 L 78 270 L 28 332 L 0 318 Z" fill="{outfit_dark}" opacity="0.75"/>')
        g.append(f'<path d="M 0 318 L 0 590" stroke="{outfit_dark}" stroke-width="3" opacity="0.5"/>')
        if p.get("buttons"):
            for by in (370, 430, 490):
                g.append(f'<circle cx="12" cy="{by}" r="5" fill="{p["buttons"]}" opacity="0.85"/>')
    # ---- ears ----
    g.append(f'<ellipse cx="-80" cy="6" rx="15" ry="22" fill="{shadow}"/>')
    g.append(f'<ellipse cx="80" cy="6" rx="15" ry="22" fill="{shadow}"/>')
    # ---- face ----
    g.append(f'<path d="M 0 -94 C 52 -94 82 -58 82 -6 C 82 46 52 92 0 96 C -52 92 -82 46 -82 -6 C -82 -58 -52 -94 0 -94 Z" fill="url(#{prefix}skin)"/>')
    # cheeks
    g.append(f'<ellipse cx="-48" cy="30" rx="22" ry="11" fill="url(#{prefix}blush)"/>')
    g.append(f'<ellipse cx="48" cy="30" rx="22" ry="11" fill="url(#{prefix}blush)"/>')
    # brows
    brow = p.get("brow", hair)
    g.append(f'<path d="M -48 -24 C -38 -31 -24 -31 -14 -25" stroke="{brow}" stroke-width="5" fill="none" stroke-linecap="round"/>')
    g.append(f'<path d="M 14 -25 C 24 -31 38 -31 48 -24" stroke="{brow}" stroke-width="5" fill="none" stroke-linecap="round"/>')
    # eyes
    eye = p.get("eye", "#2a1e19")
    for ex in (-31, 31):
        g.append(f'<path d="M {ex - 15} 4 C {ex - 8} -6 {ex + 8} -6 {ex + 15} 4 C {ex + 8} 10 {ex - 8} 10 {ex - 15} 4 Z" fill="{eye}"/>')
        g.append(f'<circle cx="{ex + 4}" cy="1.5" r="1.9" fill="#fff7ea" opacity="0.85"/>')
        g.append(f'<path d="M {ex - 14} -1 C {ex - 6} -8 {ex + 6} -8 {ex + 14} -1" stroke="{p.get("lid", "#1c1412")}" stroke-width="2.6" fill="none" stroke-linecap="round"/>')
    # nose
    g.append(f'<path d="M 1 4 C -2 18 2 27 9 28" stroke="{mix(shadow, "#5a3528", 0.35)}" stroke-width="3.4" fill="none" stroke-linecap="round" opacity="0.75"/>')
    g.append(f'<path d="M 4 30 C 7 32 11 32 13 30" stroke="{shadow}" stroke-width="2.6" fill="none" stroke-linecap="round" opacity="0.6"/>')
    # lips
    lips = p.get("lips", "#a45a52")
    g.append(f'<path d="M -19 49 C -9 42 -2 44 0 46 C 2 44 9 42 19 49 C 9 52 -9 52 -19 49 Z" fill="{mix(lips, "#000000", 0.18)}"/>')
    g.append(f'<path d="M -16 51 C -7 63 7 63 16 51 C 7 55 -7 55 -16 51 Z" fill="{lips}"/>')
    g.append(f'<path d="M -8 57 C -3 59 3 59 8 57" stroke="#ffffff" stroke-width="1.6" opacity="0.22" fill="none" stroke-linecap="round"/>')
    # ---- front hair / headwear ----
    if style in ("long", "bob", "bun", "short"):
        if style == "short":
            g.append(f'<path d="M -86 -34 C -78 -94 -32 -110 14 -106 C 60 -102 88 -68 86 -26 C 62 -52 30 -60 6 -48 C -16 -66 -60 -60 -86 -34 Z" fill="url(#{prefix}hair)"/>')
            g.append(f'<path d="M -74 -58 C -52 -88 -12 -96 22 -90" stroke="{hair_hi}" stroke-width="5" fill="none" opacity="0.35" stroke-linecap="round"/>')
        else:
            g.append(f'<path d="M -84 -26 C -74 -88 -28 -108 16 -104 C 62 -100 88 -64 84 -16 C 64 -52 34 -64 4 -42 C -24 -66 -62 -58 -84 -26 Z" fill="url(#{prefix}hair)"/>')
            g.append(f'<path d="M -72 -52 C -46 -86 -4 -94 28 -86" stroke="{hair_hi}" stroke-width="5" fill="none" opacity="0.35" stroke-linecap="round"/>')
            if style == "long":
                g.append(f'<path d="M -84 -20 C -94 22 -92 60 -82 88 L -68 84 C -76 52 -76 16 -70 -10 Z" fill="{hair}"/>')
                g.append(f'<path d="M 84 -20 C 94 22 92 60 82 88 L 68 84 C 76 52 76 16 70 -10 Z" fill="{hair}"/>')
            if style == "bob":
                g.append(f'<path d="M -86 -22 C -98 12 -96 46 -86 70 L -70 68 C -78 40 -78 12 -72 -12 Z" fill="{hair}"/>')
                g.append(f'<path d="M 86 -22 C 98 12 96 46 86 70 L 70 68 C 78 40 78 12 72 -12 Z" fill="{hair}"/>')
    elif style == "beanie":
        bc, cuff = p.get("beanie", "#c98b3c"), p.get("beanie_cuff", "#e6b061")
        g.append(f'<path d="M -86 -18 C -92 18 -90 44 -82 62 L -68 58 C -75 38 -76 12 -72 -16 Z" fill="{hair}"/>')
        g.append(f'<path d="M 86 -18 C 92 18 90 44 82 62 L 68 58 C 75 38 76 12 72 -16 Z" fill="{hair}"/>')
        g.append(f'<circle cx="0" cy="-152" r="30" fill="{mix(bc, "#ffffff", 0.18)}"/>')
        g.append(f'<circle cx="0" cy="-152" r="30" fill="none" stroke="{mix(bc, "#000000", 0.25)}" stroke-width="3" opacity="0.5"/>')
        g.append(f'<path d="M -88 -30 C -90 -112 -44 -146 0 -146 C 44 -146 90 -112 88 -30 C 52 -58 -52 -58 -88 -30 Z" fill="{bc}"/>')
        g.append(f'<path d="M -84 -56 C -70 -104 -34 -128 0 -130" stroke="#ffffff" stroke-width="5" fill="none" opacity="0.22" stroke-linecap="round"/>')
        g.append(f'<rect x="-92" y="-58" width="184" height="44" rx="22" fill="{cuff}"/>')
        for i in range(-3, 4):
            g.append(f'<path d="M {i * 24} -48 L {i * 24} -24" stroke="{mix(cuff, "#000000", 0.22)}" stroke-width="3" opacity="0.45" stroke-linecap="round"/>')
    # glasses
    if p.get("glasses"):
        g.append(f'<rect x="-54" y="-12" width="46" height="34" rx="10" fill="none" stroke="#1b1714" stroke-width="5"/>')
        g.append(f'<rect x="8" y="-12" width="46" height="34" rx="10" fill="none" stroke="#1b1714" stroke-width="5"/>')
        g.append(f'<path d="M -8 2 C -5 0 5 0 8 2" stroke="#1b1714" stroke-width="4.5" fill="none"/>')
        g.append(f'<path d="M -54 0 L -80 -4 M 54 0 L 80 -4" stroke="#1b1714" stroke-width="4.5"/>')
    # scarf
    if p.get("scarf"):
        sc, scd = p["scarf"], p["scarf_dark"]
        g.append(f'<path d="M -34 96 C -8 110 10 110 34 96 L 34 138 C 10 152 -10 152 -34 138 Z" fill="{mix(sc, "#000000", 0.18)}"/>')
        g.append(f'<path d="M -120 180 C -70 150 70 150 120 180 L 148 258 C 80 302 -80 302 -148 258 Z" fill="{sc}"/>')
        g.append(f'<path d="M 44 272 C 66 340 72 420 70 512 L 8 512 C 14 430 10 350 -8 286 Z" fill="{scd}"/>')
        g.append(f'<path d="M -142 238 C -80 278 80 278 142 238" stroke="{scd}" stroke-width="4" fill="none" opacity="0.55"/>')
        for i in range(-2, 3):
            g.append(f'<path d="M {i * 44} 232 L {i * 44 + 10} 282" stroke="{mix(sc, "#ffffff", 0.25)}" stroke-width="6" opacity="0.35" stroke-linecap="round"/>')
        g.append(f'<path d="M 28 360 L 60 358 M 30 404 L 64 402 M 32 448 L 66 446" stroke="{mix(scd, "#ffffff", 0.25)}" stroke-width="6" opacity="0.35" stroke-linecap="round"/>')
    # rim light
    rim = p.get("rim")
    if rim:
        g.append(f'<path d="M 67 -62 C 88 -36 92 4 80 42" stroke="{rim}" stroke-width="5" fill="none" opacity="0.55" stroke-linecap="round"/>')
        g.append(f'<path d="M 188 330 C 226 396 246 480 252 588" stroke="{rim}" stroke-width="5" fill="none" opacity="0.32" stroke-linecap="round"/>')

    outer = (f'<g transform="translate({cx},{cy}) scale({s})">'
             f'<g transform="translate(-6, 12)" opacity="0.18"><ellipse cx="0" cy="120" rx="240" ry="460" fill="#000000"/></g>'
             + "".join(g) + "</g>")
    return defs, outer
