"""Portrait-led mock artworks: snow night, studio portraits and cafe scenes."""
from __future__ import annotations

import random

from common import dot, lin, mix, person, rad, write


# ---------------------------------------------------------------------------
# 1. Winter night portraits (square 1024)
# ---------------------------------------------------------------------------
def snow():
    variants = [
        {
            "bg": ("#0b1724", "#1a3850", "#08111a"), "moon": (772, 214, 148), "moon_c": ("#ffe0ae", "#f0a35c"),
            "dx": 0, "beanie": "#d09a43", "cuff": "#e6b765", "scarf": "#d97a38", "scarf_dark": "#b25c25",
            "coat": "#1f3348", "coat_dark": "#132235", "rim": "#ffd08f", "snow": 70,
            "skyline": "#13293b", "lamp": (150, 120, "#ffb86b"),
        },
        {
            "bg": ("#231a2e", "#4a2d44", "#180f1c"), "moon": (246, 236, 132), "moon_c": ("#ffe6d2", "#e79aa8"),
            "dx": 34, "beanie": "#2f7f83", "cuff": "#54a3a3", "scarf": "#efe2cb", "scarf_dark": "#cbb89d",
            "coat": "#262b3a", "coat_dark": "#171b26", "rim": "#ffd2b8", "snow": 86,
            "skyline": "#2a2036", "lamp": (866, 150, "#f3a6b8"),
        },
        {
            "bg": ("#0f1f1a", "#22463c", "#081310"), "moon": (812, 170, 126), "moon_c": ("#fff0c9", "#e2c176"),
            "dx": -26, "beanie": "#b5502f", "cuff": "#d47552", "scarf": "#cfc49c", "scarf_dark": "#a89a73",
            "coat": "#3a2c25", "coat_dark": "#241b17", "rim": "#ffe0a8", "snow": 58,
            "skyline": "#152e26", "lamp": (128, 172, "#ffcf8a"),
        },
        {
            "bg": ("#0b1a30", "#22456d", "#081221"), "moon": (294, 210, 164), "moon_c": ("#f7f1e3", "#a9c7e6"),
            "dx": 14, "beanie": "#e3d3b6", "cuff": "#f3e8d2", "scarf": "#9c3c34", "scarf_dark": "#74261f",
            "coat": "#283a4e", "coat_dark": "#192636", "rim": "#d6e8ff", "snow": 94,
            "skyline": "#12273f", "lamp": (872, 168, "#ffc882"),
        },
    ]
    for i, v in enumerate(variants):
        rng = random.Random(100 + i * 17)
        W = H = 1024
        mx, my, mr = v["moon"]
        defs = [
            lin("bg", 0, 0, 0.35, 1, [(0, v["bg"][0]), (0.55, v["bg"][1]), (1, v["bg"][2])]),
            rad("moon", 0.5, 0.5, 0.5, [(0, v["moon_c"][0]), (0.55, v["moon_c"][0], 0.9), (1, v["moon_c"][1], 0)]),
            rad("halo", 0.5, 0.5, 0.5, [(0, v["moon_c"][1], 0.38), (0.6, v["moon_c"][1], 0.12), (1, v["moon_c"][1], 0)]),
            rad("lampglow", 0.5, 0.5, 0.5, [(0, v["lamp"][2], 0.5), (0.5, v["lamp"][2], 0.16), (1, v["lamp"][2], 0)]),
            rad("vignette", 0.5, 0.46, 0.78, [(0, "#000000", 0), (0.62, "#000000", 0), (1, "#03060a", 0.72)]),
            lin("ground", 0, 0, 0, 1, [(0, "#ffffff", 0.0), (1, "#cfe0ed", 0.16)]),
        ]
        b = [f'<rect width="{W}" height="{H}" fill="url(#bg)"/>']
        # moon + halo
        lx, ly, lc = v["lamp"]
        b.append(dot(lx, ly, 290, "url(#lampglow)"))
        b.append(dot(lx, ly, 13, "#fff4df", 0.9))
        b.append(dot(mx, my, mr * 2.5, "url(#halo)"))
        b.append(dot(mx, my, mr, "url(#moon)"))
        b.append(f'<circle cx="{mx}" cy="{my}" r="{mr}" fill="none" stroke="#ffffff" stroke-width="2" opacity="0.16"/>')
        # distant skyline / bridge
        sky = [f'<g fill="{v["skyline"]}" opacity="0.85">']
        x = 0
        while x < W:
            bw = rng.randint(54, 128)
            bh = rng.randint(90, 230)
            sky.append(f'<rect x="{x}" y="{700 - bh}" width="{bw}" height="{bh + 340}"/>')
            for wy in range(700 - bh + 22, 690, 38):
                for wx in range(x + 14, x + bw - 14, 26):
                    if rng.random() < 0.34:
                        sky.append(f'<rect x="{wx}" y="{wy}" width="9" height="14" fill="{v["moon_c"][1]}" opacity="0.5"/>')
            x += bw + rng.randint(6, 26)
        sky.append("</g>")
        b.append("".join(sky))
        # soft falling snow behind figure
        for _ in range(v["snow"] // 2):
            sx, sy = rng.uniform(0, W), rng.uniform(0, H * 0.92)
            b.append(dot(sx, sy, rng.uniform(1.2, 3.8), "#f4f8ff", rng.uniform(0.12, 0.5)))
        # snow drift at bottom
        b.append(f'<path d="M 0 930 C 180 890 300 950 500 930 C 700 910 860 880 1024 920 L 1024 1024 L 0 1024 Z" fill="url(#ground)"/>')
        # figure
        p = {
            "skin": "#e7b597", "skin_shadow": "#b97e63", "hair": "#2a1b16", "hair_hi": "#5c3c2e",
            "outfit": v["coat"], "outfit_dark": v["coat_dark"], "style": "beanie",
            "beanie": v["beanie"], "beanie_cuff": v["cuff"],
            "scarf": v["scarf"], "scarf_dark": v["scarf_dark"],
            "lips": "#b25f58", "rim": v["rim"], "brow": "#2a1b16",
        }
        pdefs, pbody = person(512 + v["dx"], 436, 1.12, p, f"s{i}")
        defs.append(pdefs)
        b.append(pbody)
        # warm lamp bokeh + foreground snow
        b.append(dot(lx + 40, ly + 120, 58, lc, 0.10))
        for _ in range(v["snow"] // 2):
            sx, sy = rng.uniform(0, W), rng.uniform(0, H)
            b.append(dot(sx, sy, rng.uniform(2.2, 6.4), "#f6faff", rng.uniform(0.10, 0.44)))
        for _ in range(7):
            sx, sy = rng.uniform(20, W - 20), rng.uniform(40, H - 80)
            b.append(dot(sx, sy, rng.uniform(14, 34), "#ffffff", rng.uniform(0.03, 0.08)))
        b.append(f'<rect width="{W}" height="{H}" fill="url(#vignette)"/>')
        write(f"snow-{i + 1}", W, H, "".join(defs), "".join(b))


# ---------------------------------------------------------------------------
# 2. Studio editorial portraits (3:4, 864 x 1152)
# ---------------------------------------------------------------------------
def studio():
    defs_specs = [
        {
            "bg": ("#d3c2ab", "#b49d83"), "accent": "#8f7a60", "shape": "#e7d8c2",
            "p": {"skin": "#e8b898", "skin_shadow": "#bb8164", "hair": "#2a1c17", "hair_hi": "#5a3c2e",
                  "outfit": "#eadcc6", "outfit_dark": "#c4ad8d", "shirt": "#f1e8d7", "style": "long",
                  "lips": "#b5655c", "rim": "#fff1dc", "turtleneck": True},
        },
        {
            "bg": ("#9fb0b1", "#7b9095"), "accent": "#5b7077", "shape": "#c3d1d0",
            "p": {"skin": "#e4b294", "skin_shadow": "#b57b60", "hair": "#1f1714", "hair_hi": "#4c352b",
                  "outfit": "#2f3e52", "outfit_dark": "#1c2838", "shirt": "#f0ebe1", "style": "bob",
                  "lips": "#a85552", "rim": "#eef5f5", "buttons": "#c9b58f"},
        },
        {
            "bg": ("#bf8567", "#98624b"), "accent": "#6e4232", "shape": "#e0a88c",
            "p": {"skin": "#cf9c76", "skin_shadow": "#9c6a4b", "hair": "#221a16", "hair_hi": "#48362b",
                  "outfit": "#727650", "outfit_dark": "#4b4f35", "shirt": "#ede3d2", "style": "short",
                  "lips": "#9c5a4c", "rim": "#ffe1c4", "buttons": "#d8c7a6"},
        },
        {
            "bg": ("#7c8b95", "#5c6b76"), "accent": "#3d4a54", "shape": "#a5b3bb",
            "p": {"skin": "#d2a17d", "skin_shadow": "#9e6f51", "hair": "#1c1715", "hair_hi": "#43352c",
                  "outfit": "#343a42", "outfit_dark": "#1e2228", "shirt": "#e8e0d1", "style": "short",
                  "lips": "#94584b", "rim": "#e6eff5", "glasses": True, "buttons": "#b8b1a3"},
        },
    ]
    W, H = 864, 1152
    for i, sp in enumerate(defs_specs):
        defs = [
            lin("bg", 0, 0, 0.25, 1, [(0, sp["bg"][0]), (0.6, sp["bg"][1]), (1, mix(sp["bg"][1], "#000000", 0.16))]),
            rad("floor", 0.5, 0.5, 0.5, [(0, "#000000", 0.0), (0.7, "#000000", 0.0), (1, "#000000", 0.28)]),
            lin("light", 0, 0, 1, 1, [(0, "#ffffff", 0.22), (0.6, "#ffffff", 0.02), (1, "#ffffff", 0.0)]),
        ]
        b = [f'<rect width="{W}" height="{H}" fill="url(#bg)"/>']
        # backdrop geometric composition
        b.append(f'<circle cx="432" cy="430" r="300" fill="{sp["shape"]}" opacity="0.55"/>')
        b.append(f'<path d="M 0 0 L 360 0 L 150 1152 L 0 1152 Z" fill="{sp["accent"]}" opacity="0.26"/>')
        b.append(f'<path d="M 620 0 L 864 0 L 864 300 Z" fill="{sp["shape"]}" opacity="0.35"/>')
        b.append(f'<path d="M 700 720 C 790 640 850 700 864 820 L 864 1152 L 730 1152 Z" fill="{sp["accent"]}" opacity="0.20"/>')
        b.append(f'<rect x="64" y="64" width="736" height="1024" fill="none" stroke="{sp["shape"]}" stroke-width="2" opacity="0.35"/>')
        # floor shadow
        b.append(f'<ellipse cx="432" cy="1108" rx="330" ry="46" fill="#000000" opacity="0.22"/>')
        # person
        p = dict(sp["p"])
        pdefs, pbody = person(432, 418, 1.26, p, f"t{i}")
        defs.append(pdefs)
        b.append(pbody)
        b.append(f'<rect width="{W}" height="{H}" fill="url(#light)"/>')
        b.append(f'<rect width="{W}" height="{H}" fill="url(#floor)"/>')
        write(f"studio-{i + 1}", W, H, "".join(defs), "".join(b))


# ---------------------------------------------------------------------------
# 3. Cafe moments (3:4, 864 x 1152)
# ---------------------------------------------------------------------------
def cafe():
    specs = [
        {
            "wall": ("#32221a", "#4b3122"), "sky": ("#f7c98f", "#9fb9c4"), "p": {
                "skin": "#e7b697", "skin_shadow": "#b77c60", "hair": "#261a15", "hair_hi": "#573b2d",
                "outfit": "#b65f3f", "outfit_dark": "#83402a", "shirt": "#efe2cd", "style": "bun",
                "lips": "#ad5c55", "rim": "#ffd7a3", "turtleneck": True},
            "px": 332, "py": 492, "ps": 1.08, "lamp": "#ffcf8f",
        },
        {
            "wall": ("#1f2621", "#334133"), "sky": ("#d8e1cd", "#8ea9a2"), "p": {
                "skin": "#cf9e79", "skin_shadow": "#9b6c4e", "hair": "#1d1815", "hair_hi": "#44342a",
                "outfit": "#4f6a4a", "outfit_dark": "#324630", "shirt": "#e9e1d2", "style": "short",
                "lips": "#95574b", "rim": "#f3edd6", "glasses": True},
            "px": 356, "py": 482, "ps": 1.06, "lamp": "#ffd7a0",
        },
        {
            "wall": ("#2a2027", "#45303a"), "sky": ("#f2d3b5", "#a4b6c8"), "p": {
                "skin": "#e8b898", "skin_shadow": "#bb8164", "hair": "#2b1c17", "hair_hi": "#603f30",
                "outfit": "#707a55", "outfit_dark": "#4a5137", "shirt": "#f0e6d5", "style": "long",
                "lips": "#b4625a", "rim": "#ffe6cd"},
            "px": 318, "py": 500, "ps": 1.07, "lamp": "#ffd39a",
        },
    ]
    W, H = 864, 1152
    for i, sp in enumerate(specs):
        defs = [
            lin("wall", 0, 0, 0.4, 1, [(0, sp["wall"][0]), (1, sp["wall"][1])]),
            lin("sky", 0, 0, 0.4, 1, [(0, sp["sky"][0]), (1, sp["sky"][1])]),
            lin("table", 0, 0, 0, 1, [(0, "#6a452e"), (0.35, "#553522"), (1, "#2a1910")]),
            rad("lampglow", 0.5, 0.5, 0.5, [(0, sp["lamp"], 0.55), (0.5, sp["lamp"], 0.16), (1, sp["lamp"], 0)]),
            rad("sun", 0.5, 0.5, 0.5, [(0, "#fff3da", 0.45), (1, "#fff3da", 0)]),
            lin("shaft", 0, 0, 1, 1, [(0, "#fff0d2", 0.16), (1, "#fff0d2", 0.0)]),
        ]
        b = [f'<rect width="{W}" height="{H}" fill="url(#wall)"/>']
        # wall panelling
        b.append('<rect x="0" y="700" width="864" height="10" fill="#1a110c" opacity="0.5"/>')
        for x in range(60, 520, 92):
            b.append(f'<rect x="{x}" y="150" width="56" height="520" fill="none" stroke="#ffffff" stroke-width="2" opacity="0.05"/>')
        # window
        b.append('<rect x="566" y="84" width="238" height="586" rx="14" fill="#1b120d"/>')
        b.append('<rect x="580" y="98" width="210" height="558" rx="8" fill="url(#sky)"/>')
        b.append('<circle cx="686" cy="540" r="240" fill="url(#sun)"/>')
        # street bokeh in window
        for k, (bx, by, br, col, op) in enumerate([
            (626, 372, 20, "#fff3d0", 0.7), (692, 414, 28, "#ffd08a", 0.45),
            (750, 346, 16, "#ffb36b", 0.6), (642, 470, 10, "#ffffff", 0.5),
            (768, 486, 22, "#f7a35c", 0.32), (714, 520, 13, "#fff0c8", 0.5)]):
            b.append(dot(bx, by, br, col, op))
        # skyline in window
        b.append('<g fill="#3b3a3f" opacity="0.55"><rect x="584" y="520" width="56" height="136"/><rect x="644" y="486" width="44" height="170"/><rect x="692" y="544" width="66" height="112"/><rect x="752" y="504" width="36" height="152"/></g>')
        b.append('<path d="M 685 98 L 685 656 M 580 330 L 790 330" stroke="#1b120d" stroke-width="10"/>')
        # pendant lamp
        lx = 246
        b.append(f'<path d="M {lx} 0 L {lx} 192" stroke="#15100c" stroke-width="5"/>')
        b.append(dot(lx, 236, 250, "url(#lampglow)"))
        b.append(f'<path d="M {lx - 76} 240 C {lx - 66} 190 {lx - 26} 172 {lx} 172 C {lx + 26} 172 {lx + 66} 190 {lx + 76} 240 Z" fill="#2a1c14"/>')
        b.append(f'<ellipse cx="{lx}" cy="240" rx="72" ry="12" fill="{sp["lamp"]}" opacity="0.9"/>')
        b.append(f'<ellipse cx="{lx}" cy="242" rx="38" ry="6" fill="#fff6e2"/>')
        # plant leaves left
        b.append('<g fill="#33422f">')
        for d in [
            "M 20 1152 C 60 940 30 760 -20 610 C 70 720 112 900 92 1152 Z",
            "M 0 940 C 80 840 150 800 210 790 C 160 860 96 920 30 980 Z",
            "M 40 1050 C 150 1000 230 1010 300 1050 C 220 1080 130 1090 20 1100 Z",
        ]:
            b.append(f'<path d="{d}"/>')
        b.append('</g>')
        b.append('<g stroke="#597052" stroke-width="4" fill="none" opacity="0.6"><path d="M 30 1120 C 48 920 28 760 -8 630"/><path d="M 20 960 C 90 866 146 824 196 802"/></g>')
        # person
        p = dict(sp["p"])
        pdefs, pbody = person(sp["px"], sp["py"], sp["ps"], p, f"c{i}")
        defs.append(pdefs)
        b.append(pbody)
        # light shaft from window over the person
        b.append('<path d="M 580 120 L 790 120 L 520 900 L 180 900 Z" fill="url(#shaft)"/>')
        # table
        b.append('<rect x="0" y="930" width="864" height="222" fill="url(#table)"/>')
        b.append('<rect x="0" y="930" width="864" height="5" fill="#d8a878" opacity="0.35"/>')
        # cup + saucer
        b.append('<ellipse cx="592" cy="1012" rx="118" ry="26" fill="#1c110a" opacity="0.35"/>')
        b.append('<ellipse cx="592" cy="1002" rx="110" ry="24" fill="#e8dcc8"/>')
        b.append('<ellipse cx="592" cy="996" rx="82" ry="16" fill="#cdbda4"/>')
        b.append('<path d="M 548 918 C 548 970 562 996 592 996 C 622 996 636 970 636 918 Z" fill="#f1e7d6"/>')
        b.append('<path d="M 548 918 C 570 930 614 930 636 918 L 636 930 C 614 942 570 942 548 930 Z" fill="#c9b79d"/>')
        b.append('<ellipse cx="592" cy="920" rx="44" ry="11" fill="#5b3620"/>')
        b.append('<ellipse cx="592" cy="918" rx="38" ry="8" fill="#7a4a2c"/>')
        b.append('<path d="M 636 938 C 672 934 678 972 638 976" stroke="#f1e7d6" stroke-width="10" fill="none" stroke-linecap="round"/>')
        for k, dx in enumerate((-16, 4, 22)):
            b.append(f'<path d="M {588 + dx} 902 C {580 + dx} 876 {598 + dx} 862 {590 + dx} 838" stroke="#fff3dd" stroke-width="5" fill="none" opacity="0.28" stroke-linecap="round"/>')
        # small book / napkin on table
        b.append('<rect x="232" y="1002" width="190" height="26" rx="5" fill="#2e3a3f"/>')
        b.append('<rect x="244" y="984" width="166" height="22" rx="4" fill="#d7c7ad"/>')
        b.append(f'<rect width="{W}" height="{H}" fill="#ffcf94" opacity="0.05"/>')
        write(f"cafe-{i + 1}", W, H, "".join(defs), "".join(b))
