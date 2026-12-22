"""Still life, rain-streaked train window and abstract light studies."""
from __future__ import annotations

import math
import random

from common import dot, lin, mix, rad, write


# ---------------------------------------------------------------------------
# 1. Ceramic still life (3:4, 864 x 1152)
# ---------------------------------------------------------------------------
def still():
    specs = [
        {
            "wall": ("#ece1d1", "#d7c5ad"), "niche": ("#d2bea3", "#bda587"), "table": ("#b89674", "#8a6a4d"),
            "bottle": ("#7c3a22", "#c56d43", "#e9a27a"), "round": ("#baa98d", "#efe4d1", "#fff6e8"),
            "bowl": ("#56613d", "#8d9a66", "#b4bf8b"), "cloth": ("#f3ebdd", "#d7c8b2"),
            "fruit": "#d4863a", "leaf": ("#5f6f48", "#8b9a6e"), "mirror": False,
        },
        {
            "wall": ("#dde0d9", "#c1c8bd"), "niche": ("#aab5aa", "#939f94"), "table": ("#8f8b79", "#64604e"),
            "bottle": ("#3e5666", "#738d9c", "#a6bdc9"), "round": ("#8a4630", "#c47655", "#e8a98b"),
            "bowl": ("#b6a688", "#e7dbc4", "#f6efe0"), "cloth": ("#e9e7dc", "#c3c1b2"),
            "fruit": "#c9823e", "leaf": ("#4d6156", "#7c917f"), "mirror": True,
        },
    ]
    W, H = 864, 1152
    for vi, sp in enumerate(specs):
        rng = random.Random(2100 + vi * 13)
        m = -1 if sp["mirror"] else 1

        def fx(x):
            return 864 - x if sp["mirror"] else x

        defs = [
            lin("wall", 0, 0, 0.3, 1, [(0, sp["wall"][0]), (1, sp["wall"][1])]),
            lin("niche", 0, 0, 0, 1, [(0, sp["niche"][1]), (0.35, sp["niche"][0]), (1, sp["niche"][1])]),
            lin("table", 0, 0, 0, 1, [(0, sp["table"][0]), (0.55, sp["table"][1]), (1, mix(sp["table"][1], "#000000", 0.25))]),
            lin("bottle", 0, 0, 1, 0, [(0, sp["bottle"][0]), (0.38, sp["bottle"][1]), (0.62, sp["bottle"][2]), (1, sp["bottle"][0])]),
            lin("round", 0, 0, 1, 0, [(0, sp["round"][0]), (0.42, sp["round"][1]), (0.68, sp["round"][2]), (1, sp["round"][0])]),
            lin("bowl", 0, 0, 1, 0, [(0, sp["bowl"][0]), (0.45, sp["bowl"][1]), (1, sp["bowl"][0])]),
            lin("cloth", 0, 0, 0.4, 1, [(0, sp["cloth"][0]), (1, sp["cloth"][1])]),
            rad("lamp", 0.5, 0.5, 0.5, [(0, "#fff3d9", 0.5), (0.6, "#fff3d9", 0.1), (1, "#fff3d9", 0)]),
            rad("vig", 0.5, 0.48, 0.75, [(0, "#000000", 0), (0.68, "#000000", 0), (1, "#1a120b", 0.34)]),
        ]
        b = [f'<rect width="{W}" height="{H}" fill="url(#wall)"/>']
        # light shaft from top-left
        b.append(f'<path d="M {fx(0)} 0 L {fx(560)} 0 L {fx(300)} 860 L {fx(0)} 700 Z" fill="#fff4de" opacity="0.16"/>')
        b.append(f'<path d="M {fx(120)} 0 L {fx(210)} 0 L {fx(40)} 640 L {fx(0)} 640 L {fx(0)} 520 Z" fill="#fffaf0" opacity="0.14"/>')
        # wall texture: thin decorative arc + leaf shadows
        b.append(f'<path d="M {fx(96)} 340 C {fx(110)} 210 {fx(220)} 140 {fx(330)} 150" fill="none" stroke="{mix(sp["niche"][1], "#ffffff", 0.2)}" stroke-width="2" opacity="0.5"/>')
        for k in range(5):
            lx, ly = fx(120 + k * 36), 190 + k * 34
            b.append(f'<ellipse cx="{lx}" cy="{ly}" rx="42" ry="13" transform="rotate({-28 * m} {lx} {ly})" fill="{sp["leaf"][0]}" opacity="0.14"/>')
        # arch niche
        b.append(f'<path d="M 270 852 L 270 412 A 162 162 0 0 1 594 412 L 594 852 Z" fill="url(#niche)"/>')
        b.append(f'<path d="M 286 852 L 286 414 A 146 146 0 0 1 578 414 L 578 852" fill="none" stroke="#000000" stroke-width="3" opacity="0.14"/>')
        b.append(f'<path d="M 270 852 L 270 412 A 162 162 0 0 1 594 412" fill="none" stroke="{mix(sp["niche"][0], "#ffffff", 0.35)}" stroke-width="4" opacity="0.55"/>')
        # table
        b.append('<rect x="0" y="846" width="864" height="306" fill="url(#table)"/>')
        b.append(f'<rect x="0" y="846" width="864" height="4" fill="{mix(sp["table"][0], "#ffffff", 0.35)}" opacity="0.6"/>')
        b.append(f'<rect x="0" y="846" width="864" height="26" fill="#000000" opacity="0.10"/>')
        # cloth drape on table
        b.append(f'<path d="M {fx(110)} 892 C {fx(190)} 866 {fx(300)} 878 {fx(368)} 902 C {fx(396)} 942 {fx(378)} 1004 {fx(352)} 1046 C {fx(290)} 1062 {fx(206)} 1054 {fx(160)} 1024 C {fx(126)} 988 {fx(110)} 936 {fx(110)} 892 Z" fill="url(#cloth)"/>')
        for k, xx in enumerate((160, 224, 296)):
            b.append(f'<path d="M {fx(xx)} 902 C {fx(xx + 8)} 940 {fx(xx + 26)} 986 {fx(xx + 34)} 1030" stroke="{sp["cloth"][1]}" stroke-width="3" fill="none" opacity="0.6" stroke-linecap="round"/>')
        # shadows under vessels
        b.append(f'<ellipse cx="{fx(326)}" cy="862" rx="96" ry="15" fill="#000000" opacity="0.22"/>')
        b.append(f'<ellipse cx="{fx(546)}" cy="862" rx="86" ry="14" fill="#000000" opacity="0.2"/>')
        b.append(f'<ellipse cx="{fx(430)}" cy="986" rx="92" ry="16" fill="#000000" opacity="0.22"/>')
        b.append(f'<ellipse cx="{fx(206)}" cy="864" rx="52" ry="10" fill="#000000" opacity="0.2"/>')
        # tall bottle
        bx = fx(330)
        b.append(f'<path d="M {bx - 14} 548 L {bx + 14} 548 L {bx + 16} 590 C {bx + 16} 604 {bx + 42} 618 {bx + 46} 652 L {bx + 52} 846 L {bx - 52} 846 L {bx - 46} 652 C {bx - 42} 618 {bx - 16} 604 {bx - 16} 590 Z" fill="url(#bottle)"/>')
        b.append(f'<rect x="{bx - 19}" y="532" width="38" height="20" rx="6" fill="{sp["bottle"][0]}"/>')
        b.append(f'<rect x="{bx - 19}" y="532" width="38" height="7" rx="3.5" fill="{sp["bottle"][2]}" opacity="0.5"/>')
        b.append(f'<path d="M {bx - 24} 668 C {bx - 30} 730 {bx - 30} 790 {bx - 28} 832" stroke="#ffffff" stroke-width="8" fill="none" opacity="0.28" stroke-linecap="round"/>')
        b.append(f'<path d="M {bx - 46} 652 C {bx - 42} 618 {bx - 16} 604 {bx - 16} 590" stroke="{sp["bottle"][2]}" stroke-width="3" fill="none" opacity="0.55"/>')
        # branch from bottle
        b.append(f'<path d="M {bx} 536 C {bx + 14} 474 {bx - 22} 428 {bx + 2} 366 C {bx + 16} 330 {bx + 44} 308 {bx + 56} 272" stroke="{sp["leaf"][0]}" stroke-width="5" fill="none" stroke-linecap="round"/>')
        b.append(f'<path d="M {bx + 2} 420 C {bx + 40} 402 {bx + 64} 372 {bx + 78} 344" stroke="{sp["leaf"][0]}" stroke-width="4" fill="none" stroke-linecap="round"/>')
        for k, (lx, ly, ang, ln) in enumerate([
            (bx - 12, 470, -152, 24), (bx + 18, 430, -30, 22), (bx - 16, 392, -160, 22),
            (bx + 30, 356, -24, 24), (bx + 74, 352, -54, 20), (bx + 58, 292, -30, 22),
            (bx + 6, 330, -152, 20), (bx - 4, 440, -166, 18),
        ]):
            col = sp["leaf"][k % 2]
            b.append(f'<ellipse cx="{lx}" cy="{ly}" rx="{ln}" ry="8" transform="rotate({ang} {lx} {ly})" fill="{col}"/>')
            b.append(f'<path d="M {lx - ln + 2} {ly} L {lx + ln - 2} {ly}" transform="rotate({ang} {lx} {ly})" stroke="#ffffff" stroke-width="1.4" opacity="0.28"/>')
        # round vase
        rx = fx(546)
        b.append(f'<path d="M {rx - 16} 660 L {rx + 16} 660 L {rx + 18} 704 C {rx + 62} 734 {rx + 72} 800 {rx + 54} 846 L {rx - 54} 846 C {rx - 72} 800 {rx - 62} 734 {rx - 18} 704 Z" fill="url(#round)"/>')
        b.append(f'<ellipse cx="{rx}" cy="660" rx="16" ry="6" fill="{sp["round"][0]}"/>')
        b.append(f'<ellipse cx="{rx}" cy="660" rx="10" ry="3.5" fill="{mix(sp["round"][0], "#000000", 0.4)}"/>')
        b.append(f'<path d="M {rx - 36} 748 C {rx - 46} 786 {rx - 42} 814 {rx - 34} 832" stroke="#ffffff" stroke-width="8" fill="none" opacity="0.34" stroke-linecap="round"/>')
        b.append(f'<path d="M {rx - 62} 790 C {rx - 30} 806 {rx + 30} 806 {rx + 62} 790" stroke="{sp["round"][0]}" stroke-width="3" fill="none" opacity="0.35"/>')
        # fruit
        for (ox, oy, r) in ((fx(196), 824, 34), (fx(248), 838, 27)):
            b.append(f'<circle cx="{ox}" cy="{oy}" r="{r}" fill="{sp["fruit"]}"/>')
            b.append(f'<circle cx="{ox}" cy="{oy}" r="{r}" fill="url(#round)" opacity="0.12"/>')
            b.append(f'<path d="M {ox - r * 0.5} {oy - r * 0.34} C {ox - r * 0.2} {oy - r * 0.76} {ox + r * 0.2} {oy - r * 0.82} {ox + r * 0.46} {oy - r * 0.5}" stroke="#fff2d8" stroke-width="5" fill="none" opacity="0.45" stroke-linecap="round"/>')
            b.append(f'<path d="M {ox + 2} {oy - r + 2} C {ox + 8} {oy - r - 10} {ox + 20} {oy - r - 14} {ox + 28} {oy - r - 8}" stroke="{sp["leaf"][0]}" stroke-width="5" fill="none" stroke-linecap="round"/>')
        # front bowl
        b.append(f'<path d="M {fx(350)} 892 C {fx(358)} 946 {fx(384)} 976 {fx(432)} 976 C {fx(480)} 976 {fx(506)} 946 {fx(514)} 892 Z" fill="url(#bowl)"/>')
        b.append(f'<ellipse cx="{fx(432)}" cy="892" rx="82" ry="20" fill="{sp["bowl"][2]}"/>')
        b.append(f'<ellipse cx="{fx(432)}" cy="894" rx="68" ry="14" fill="{sp["bowl"][0]}"/>')
        b.append(f'<path d="M {fx(372)} 922 C {fx(388)} 952 {fx(408)} 964 {fx(430)} 966" stroke="#ffffff" stroke-width="6" fill="none" opacity="0.25" stroke-linecap="round"/>')
        b.append(f'<rect x="{fx(408)}" y="974" width="48" height="12" rx="5" fill="{sp["bowl"][0]}"/>')
        # warm light wash + vignette
        b.append(dot(160, 150, 520, "url(#lamp)"))
        b.append(f'<rect width="{W}" height="{H}" fill="url(#vig)"/>')
        write(f"still-{vi + 1}", W, H, "".join(defs), "".join(b))


# ---------------------------------------------------------------------------
# 2. Rain-streaked train window at dusk (16:9, 1280 x 704)
# ---------------------------------------------------------------------------
def train():
    specs = [
        {
            "sky": ("#22345c", "#74536f", "#eaa074"), "sun": ("#ffd7a6", 0.5), "city": "#1b2237",
            "lights": ["#ffc27a", "#ff7e6b", "#7fd6d2", "#ffe6b0"], "drops": 120, "tint": "#ffb07a",
            "seat": "#1b222b", "table": "#222a33", "window_tint": ("#ff9d6b", 0.10),
        },
        {
            "sky": ("#07162c", "#1a345d", "#3c5c88"), "sun": ("#bcd6ff", 0.34), "city": "#0a1324",
            "lights": ["#9fd6ff", "#ffcf8a", "#ff8d7c", "#e9f4ff"], "drops": 142, "tint": "#8fc4ff",
            "seat": "#161d26", "table": "#1d252e", "window_tint": ("#7fb1ff", 0.10),
        },
        {
            "sky": ("#182a2c", "#4d5a4c", "#d19a5e"), "sun": ("#ffe0b4", 0.42), "city": "#171f22",
            "lights": ["#ffd08a", "#ffa15f", "#9fe0c4", "#fff0cf"], "drops": 98, "tint": "#ffcf9a",
            "seat": "#1a2122", "table": "#222a2a", "window_tint": ("#f0c27a", 0.09),
        },
    ]
    W, H = 1280, 704
    for i, sp in enumerate(specs):
        rng = random.Random(3200 + i * 53)
        defs = [
            lin("int", 0, 0, 0, 1, [(0, "#151a20"), (0.6, "#11161c"), (1, "#0b0f14")]),
            lin("sky", 0, 0, 0, 1, [(0, sp["sky"][0]), (0.55, sp["sky"][1]), (1, sp["sky"][2])]),
            rad("sun", 0.5, 0.5, 0.5, [(0, sp["sun"][0], sp["sun"][1] * 1.5), (0.35, sp["sun"][0], sp["sun"][1]), (1, sp["sun"][0], 0)]),
            lin("river", 0, 0, 0, 1, [(0, sp["sky"][2], 0.55), (0.4, sp["sky"][1], 0.25), (1, "#091018", 0.8)]),
            lin("glass", 0, 0, 1, 1, [(0, "#ffffff", 0.16), (0.3, "#ffffff", 0.03), (0.62, "#ffffff", 0.0), (0.8, "#ffffff", 0.08), (1, "#ffffff", 0.0)]),
            lin("table", 0, 0, 0, 1, [(0, sp["table"]), (1, "#0c1117")]),
            lin("seat", 0, 0, 1, 1, [(0, mix(sp["seat"], "#ffffff", 0.12)), (0.5, sp["seat"]), (1, "#0c1117")]),
            rad("lamp", 0.5, 0.5, 0.5, [(0, "#ffd9a0", 0.35), (1, "#ffd9a0", 0)]),
            lin("vig", 0, 0, 0, 1, [(0, "#000000", 0.3), (0.25, "#000000", 0.0), (0.82, "#000000", 0.0), (1, "#000000", 0.45)]),
            lin("tint", 0, 0, 1, 1, [(0, sp["window_tint"][0], sp["window_tint"][1]), (1, "#000000", 0.12)]),
        ]
        defs.append('<clipPath id="win"><rect x="96" y="64" width="1088" height="470" rx="34"/></clipPath>')
        b = [f'<rect width="{W}" height="{H}" fill="url(#int)"/>']
        # wall panelling lines
        b.append('<rect x="0" y="44" width="1280" height="6" fill="#232b33" opacity="0.7"/>')
        b.append('<rect x="0" y="560" width="1280" height="3" fill="#2a323b" opacity="0.5"/>')
        # overhead warm strip
        b.append('<rect x="320" y="20" width="640" height="8" rx="4" fill="#ffe0b0" opacity="0.55"/>')
        b.append(dot(640, 28, 280, "url(#lamp)"))
        # window scene (clipped)
        b.append('<g clip-path="url(#win)">')
        b.append(f'<rect x="96" y="64" width="1088" height="470" fill="url(#sky)"/>')
        sx, sy = 860, 470
        b.append(dot(sx, sy, 330, "url(#sun)"))
        b.append(dot(sx, sy, 44, "#fff0d4", 0.85))
        # horizon glow band
        b.append(f'<rect x="96" y="430" width="1088" height="90" fill="{sp["sky"][2]}" opacity="0.35"/>')
        # distant hills
        b.append(f'<path d="M 96 492 C 220 462 320 474 430 486 C 560 500 640 470 780 478 C 900 484 1000 462 1184 484 L 1184 534 L 96 534 Z" fill="{mix(sp["city"], sp["sky"][1], 0.35)}"/>')
        # city skyline
        x = 96
        while x < 1184:
            bw = rng.randint(26, 70)
            bh = rng.randint(18, 86)
            b.append(f'<rect x="{x}" y="{492 - bh}" width="{bw}" height="{bh + 60}" fill="{sp["city"]}"/>')
            for wy in range(492 - bh + 8, 492, 14):
                for wx in range(x + 6, x + bw - 4, 11):
                    if rng.random() < 0.36:
                        b.append(f'<rect x="{wx}" y="{wy}" width="4" height="6" fill="{rng.choice(sp["lights"])}" opacity="0.75"/>')
            x += bw + rng.randint(2, 12)
        # river bank
        b.append('<rect x="96" y="500" width="1088" height="36" fill="url(#river)"/>')
        for _ in range(24):
            rx = rng.uniform(120, 1160)
            rw = rng.uniform(14, 80)
            ry = rng.uniform(504, 528)
            b.append(f'<rect x="{rx:.1f}" y="{ry:.1f}" width="{rw:.1f}" height="2.2" rx="1" fill="{rng.choice(sp["lights"])}" opacity="{rng.uniform(0.16, 0.5):.2f}"/>')
        # bokeh city lights
        for _ in range(26):
            lx = rng.uniform(120, 1168)
            ly = rng.uniform(398, 474)
            col = rng.choice(sp["lights"])
            r = rng.uniform(5, 19)
            b.append(dot(lx, ly, r * 2.2, col, 0.10))
            b.append(dot(lx, ly, r, col, rng.uniform(0.26, 0.5)))
        # speed streaks
        for _ in range(18):
            ly = rng.uniform(200, 530)
            lx = rng.uniform(80, 1100)
            lw = rng.uniform(90, 420)
            col = rng.choice([sp["sun"][0], "#ffffff", sp["sky"][2]])
            b.append(f'<rect x="{lx:.1f}" y="{ly:.1f}" width="{lw:.1f}" height="{rng.uniform(1.4, 3):.1f}" rx="1.5" fill="{col}" opacity="{rng.uniform(0.07, 0.2):.2f}"/>')
        # rain drops on the glass
        for _ in range(sp["drops"]):
            rx, ry = rng.uniform(110, 1170), rng.uniform(76, 520)
            rr = rng.uniform(1.8, 4.6)
            trail = rng.uniform(4, 42) if rng.random() < 0.35 else 0
            if trail:
                b.append(f'<path d="M {rx:.1f} {ry - trail:.1f} L {rx:.1f} {ry:.1f}" stroke="#e8f2ff" stroke-width="{rr * 0.9:.1f}" opacity="0.12" stroke-linecap="round"/>')
            b.append(f'<ellipse cx="{rx:.1f}" cy="{ry:.1f}" rx="{rr:.1f}" ry="{rr * 1.7:.1f}" fill="#ffffff" fill-opacity="0.06" stroke="#e9f2ff" stroke-opacity="0.36" stroke-width="1.1"/>')
            b.append(dot(rx - rr * 0.3, ry - rr * 0.5, max(0.7, rr * 0.26), "#ffffff", 0.55))
        # glass reflections
        b.append('<path d="M 140 64 L 420 64 L 230 534 L 96 534 L 96 150 Z" fill="url(#glass)"/>')
        b.append('<path d="M 760 64 L 900 64 L 620 534 L 520 534 Z" fill="#ffffff" opacity="0.05"/>')
        b.append(f'<rect x="96" y="64" width="1088" height="470" fill="url(#tint)"/>')
        b.append('</g>')
        # window frame
        b.append('<rect x="96" y="64" width="1088" height="470" rx="34" fill="none" stroke="#2b333c" stroke-width="16"/>')
        b.append('<rect x="96" y="64" width="1088" height="470" rx="34" fill="none" stroke="#0b0f14" stroke-width="4" opacity="0.7"/>')
        b.append('<rect x="104" y="72" width="1072" height="454" rx="28" fill="none" stroke="#4b5763" stroke-width="2" opacity="0.55"/>')
        # latch
        b.append('<rect x="628" y="532" width="24" height="16" rx="5" fill="#39434d"/>')
        # seat back (left foreground)
        b.append(f'<path d="M 0 566 C 150 548 330 560 420 610 L 460 704 L 0 704 Z" fill="url(#seat)"/>')
        b.append(f'<path d="M 0 566 C 150 548 330 560 420 610" stroke="{sp["tint"]}" stroke-width="5" fill="none" opacity="0.35"/>')
        b.append('<path d="M 52 604 C 170 590 300 602 380 640" stroke="#ffffff" stroke-width="2" fill="none" opacity="0.07"/>')
        b.append('<path d="M 96 704 L 150 618" stroke="#000000" stroke-width="5" opacity="0.25"/>')
        # table (right foreground)
        b.append(f'<rect x="0" y="612" width="1280" height="92" fill="url(#table)"/>')
        b.append(f'<rect x="0" y="612" width="1280" height="4" fill="{sp["tint"]}" opacity="0.28"/>')
        b.append('<rect x="0" y="612" width="1280" height="20" fill="#000000" opacity="0.28"/>')
        # cup on table
        b.append('<ellipse cx="986" cy="640" rx="86" ry="15" fill="#000000" opacity="0.35"/>')
        b.append('<ellipse cx="986" cy="632" rx="76" ry="13" fill="#d9d2c4"/>')
        b.append('<ellipse cx="986" cy="628" rx="56" ry="8" fill="#b7ad9c"/>')
        b.append('<path d="M 952 572 C 952 606 962 628 986 628 C 1010 628 1020 606 1020 572 Z" fill="#ece4d6"/>')
        b.append('<ellipse cx="986" cy="572" rx="34" ry="8" fill="#4a2d1e"/>')
        b.append('<path d="M 1018 586 C 1042 584 1044 608 1020 612" stroke="#ece4d6" stroke-width="8" fill="none" stroke-linecap="round"/>')
        for k, dx in enumerate((-12, 3, 16)):
            b.append(f'<path d="M {984 + dx} 558 C {976 + dx} 540 {992 + dx} 530 {984 + dx} 512" stroke="#fff2dd" stroke-width="4" fill="none" opacity="0.24" stroke-linecap="round"/>')
        # notebook on table
        b.append('<rect x="1120" y="646" width="140" height="18" rx="4" fill="#3c4650"/>')
        b.append('<rect x="1130" y="634" width="118" height="14" rx="3" fill="#d9cdb8"/>')
        # ambient light from window onto table
        b.append(dot(700, 620, 420, "url(#lamp)"))
        b.append(f'<rect width="{W}" height="{H}" fill="url(#vig)"/>')
        write(f"train-{i + 1}", W, H, "".join(defs), "".join(b))


# ---------------------------------------------------------------------------
# 3. Abstract light studies (square, 1024)
# ---------------------------------------------------------------------------
def lumen():
    W = H = 1024
    # --- v1: ember arc on graphite ---
    defs = [
        lin("bg", 0, 0, 0.4, 1, [(0, "#15191e"), (0.55, "#1b1613"), (1, "#0e1114")]),
        rad("disc", 0.45, 0.4, 0.6, [(0, "#ffe7c2"), (0.55, "#f0a35c"), (1, "#a55524")]),
        lin("arc1", 0, 0, 1, 0.4, [(0, "#f6b26b"), (0.45, "#e07c36"), (1, "#5c2a14")]),
        lin("arc2", 0, 0, 1, 0.4, [(0, "#ffd9a8", 0.9), (1, "#f0a35c", 0.15)]),
        rad("halo", 0.5, 0.5, 0.5, [(0, "#ffc27d", 0.35), (1, "#ffc27d", 0)]),
        lin("vig", 0, 0, 0, 1, [(0, "#000000", 0.12), (0.5, "#000000", 0), (1, "#000000", 0.4)]),
    ]
    b = ['<rect width="1024" height="1024" fill="url(#bg)"/>']
    b.append(dot(742, 262, 360, "url(#halo)"))
    b.append(dot(742, 262, 118, "url(#disc)"))
    b.append('<circle cx="742" cy="262" r="142" fill="none" stroke="#f0a35c" stroke-width="1.5" opacity="0.45"/>')
    b.append('<circle cx="742" cy="262" r="162" fill="none" stroke="#f0a35c" stroke-width="1" opacity="0.22"/>')
    for k, (r, w, col, op) in enumerate([(560, 54, "arc1", 0.95), (446, 26, "arc2", 0.9), (350, 100, "arc1", 0.55), (250, 10, "arc2", 0.8)]):
        b.append(f'<circle cx="328" cy="812" r="{r}" fill="none" stroke="url(#{col})" stroke-width="{w}" opacity="{op}"/>')
    b.append('<circle cx="328" cy="812" r="122" fill="none" stroke="#f6d6ae" stroke-width="2" opacity="0.65"/>')
    b.append('<path d="M 0 660 L 1024 360" stroke="#ffffff" stroke-width="1" opacity="0.12"/>')
    b.append('<path d="M 0 704 L 1024 404" stroke="#ffffff" stroke-width="1" opacity="0.08"/>')
    for k in range(9):
        b.append(dot(92 + k * 20, 128, 2.4, "#f3d6ad", 0.6 - k * 0.045))
    b.append('<rect width="1024" height="1024" fill="url(#vig)"/>')
    write("lumen-1", W, H, "".join(defs), "".join(b))

    # --- v2: paper tides ---
    defs = [
        lin("bg", 0, 0, 0.3, 1, [(0, "#f0ebdf"), (0.6, "#e4dccc"), (1, "#d4c9b6")]),
        rad("sun", 0.45, 0.4, 0.6, [(0, "#d98a55"), (0.6, "#c0602a"), (1, "#a44a1d")]),
        lin("t1", 0, 0, 1, 0, [(0, "#22302e"), (1, "#3a4f4a")]),
        lin("t2", 0, 0, 1, 0, [(0, "#b3501e"), (1, "#d8844b")]),
        lin("t3", 0, 0, 1, 0, [(0, "#7e9384"), (1, "#a9b8a8")]),
        lin("t4", 0, 0, 1, 0, [(0, "#1c2827"), (1, "#31423f")]),
    ]
    b = ['<rect width="1024" height="1024" fill="url(#bg)"/>']
    b.append(dot(292, 332, 124, "url(#sun)"))
    for k in range(7):
        b.append(f'<path d="M 0 {430 + k * 26} C 240 {392 + k * 24} 480 {470 + k * 22} 740 {428 + k * 24} C 860 {408 + k * 24} 960 {420 + k * 24} 1024 {410 + k * 24}" fill="none" stroke="#1f2a28" stroke-width="1.3" opacity="{0.24 - k * 0.025}"/>')
    b.append('<path d="M 0 610 C 190 560 330 630 520 608 C 730 584 860 520 1024 548 L 1024 800 L 0 800 Z" fill="url(#t3)"/>')
    b.append('<path d="M 0 690 C 180 646 360 704 560 682 C 760 660 900 610 1024 632 L 1024 860 L 0 860 Z" fill="url(#t1)"/>')
    b.append('<path d="M 0 768 C 210 730 400 782 600 760 C 800 738 930 700 1024 716 L 1024 930 L 0 930 Z" fill="url(#t2)"/>')
    b.append('<path d="M 0 858 C 230 820 420 872 640 850 C 820 832 950 802 1024 814 L 1024 1024 L 0 1024 Z" fill="url(#t4)"/>')
    for k in range(5):
        b.append(f'<path d="M 0 {884 + k * 20} C 260 {848 + k * 20} 480 {896 + k * 20} 700 {872 + k * 20} C 860 {854 + k * 20} 960 {838 + k * 20} 1024 {844 + k * 20}" fill="none" stroke="#f0ebdf" stroke-width="1.2" opacity="{0.2 - k * 0.03}"/>')
    b.append('<circle cx="676" cy="286" r="72" fill="none" stroke="#22302e" stroke-width="2" opacity="0.55"/>')
    b.append('<path d="M 676 198 L 676 214 M 676 358 L 676 374 M 588 286 L 604 286 M 748 286 L 764 286" stroke="#22302e" stroke-width="2" opacity="0.5"/>')
    b.append('<path d="M 836 196 C 880 148 950 152 978 200" fill="none" stroke="#b3501e" stroke-width="10" stroke-linecap="round" opacity="0.9"/>')
    b.append('<path d="M 858 222 C 892 188 940 190 958 224" fill="none" stroke="#22302e" stroke-width="4" stroke-linecap="round" opacity="0.6"/>')
    for k in range(20):
        b.append(dot(72 + (k % 5) * 18, 64 + (k // 5) * 18, 2.2, "#22302e", 0.5))
    write("lumen-2", W, H, "".join(defs), "".join(b))

    # --- v3: solar study ---
    defs = [
        lin("bg", 0, 0, 0.3, 1, [(0, "#171b19"), (0.55, "#202723"), (1, "#0c100f")]),
        rad("sun", 0.44, 0.42, 0.58, [(0, "#ffe3b3"), (0.45, "#f0a35c"), (1, "#b85a28")]),
        rad("halo", 0.5, 0.5, 0.5, [(0, "#f0a35c", 0.32), (1, "#f0a35c", 0)]),
        lin("bar", 0, 0, 0, 1, [(0, "#f0a35c", 0.4), (1, "#f0a35c", 0.0)]),
        lin("cream", 0, 0, 1, 0, [(0, "#f0e5cf"), (1, "#c9a87f")]),
    ]
    b = ['<rect width="1024" height="1024" fill="url(#bg)"/>']
    b.append(dot(512, 420, 460, "url(#halo)"))
    for (x, w, op) in ((212, 34, 0.16), (300, 14, 0.2), (724, 22, 0.14), (800, 40, 0.1)):
        b.append(f'<rect x="{x}" y="0" width="{w}" height="720" fill="url(#bar)" opacity="{op}"/>')
    for k, (r, w, op) in enumerate([(392, 2, 0.5), (318, 10, 0.35), (246, 30, 0.75), (178, 2, 0.6), (110, 14, 0.9)]):
        b.append(f'<circle cx="512" cy="430" r="{r}" fill="none" stroke="#f3c58f" stroke-width="{w}" opacity="{op}"/>')
    b.append(dot(512, 430, 88, "url(#sun)"))
    b.append('<circle cx="512" cy="430" r="88" fill="none" stroke="#ffe9c9" stroke-width="2" opacity="0.5"/>')
    b.append('<path d="M 120 850 C 300 760 740 760 904 850" fill="none" stroke="url(#cream)" stroke-width="26" stroke-linecap="round"/>')
    b.append('<path d="M 220 930 C 380 866 650 866 810 930" fill="none" stroke="#f0a35c" stroke-width="3" opacity="0.7"/>')
    for k in range(7):
        b.append(dot(160 + k * 116, 960, 3, "#f0e5cf", 0.5))
    b.append('<path d="M 0 60 L 1024 60 M 0 120 L 1024 120" stroke="#ffffff" stroke-width="1" opacity="0.06"/>')
    write("lumen-3", W, H, "".join(defs), "".join(b))

    # --- v4: signal ribbon ---
    defs = [
        lin("bg", 0, 0, 1, 1, [(0, "#10161a"), (0.55, "#131c20"), (1, "#0a0f12")]),
        lin("rib", 0, 0, 1, 0.4, [(0, "#ffb15c"), (0.42, "#f0a35c"), (0.5, "#8a5a36"), (0.56, "#4d6f73"), (1, "#4fe0c0")]),
        lin("rib2", 0, 0, 1, 0.4, [(0, "#ffd7a8", 0.7), (0.5, "#ffd7a8", 0.0), (1, "#7fe6d4", 0.5)]),
        rad("orb", 0.45, 0.4, 0.6, [(0, "#ffe6c2"), (0.6, "#ffb15c"), (1, "#c16a2c")]),
        lin("grid", 0, 0, 1, 1, [(0, "#ffffff", 0.09), (1, "#ffffff", 0.02)]),
    ]
    b = ['<rect width="1024" height="1024" fill="url(#bg)"/>']
    for k in range(1, 9):
        b.append(f'<path d="M {k * 112} 0 L {k * 112} 1024" stroke="url(#grid)" stroke-width="1"/>')
        b.append(f'<path d="M 0 {k * 112} L 1024 {k * 112}" stroke="url(#grid)" stroke-width="1"/>')
    b.append('<path d="M -60 880 C 240 900 360 560 590 470 C 740 410 860 380 1080 210" fill="none" stroke="url(#rib)" stroke-width="88" stroke-linecap="round" opacity="0.92"/>')
    b.append('<path d="M -60 780 C 250 800 340 470 580 380 C 740 318 880 300 1080 140" fill="none" stroke="url(#rib2)" stroke-width="4" stroke-linecap="round"/>')
    b.append('<path d="M -60 976 C 260 990 410 660 630 570 C 780 508 900 480 1080 330" fill="none" stroke="#f0a35c" stroke-width="2" opacity="0.55"/>')
    b.append(dot(216, 236, 132, "url(#orb)"))
    b.append('<circle cx="216" cy="236" r="164" fill="none" stroke="#4fe0c0" stroke-width="2" opacity="0.5"/>')
    b.append('<path d="M 700 760 L 860 760 L 860 920 L 700 920 Z" fill="#4fe0c0" opacity="0.9"/>')
    b.append('<path d="M 700 760 L 780 760 L 780 840 L 700 840 Z" fill="#131c20"/>')
    b.append('<circle cx="792" cy="256" r="46" fill="#f0e5cf"/>')
    b.append('<circle cx="792" cy="256" r="46" fill="none" stroke="#0e1418" stroke-width="8" opacity="0.35"/>')
    b.append('<path d="M 560 640 L 660 540" stroke="#f0e5cf" stroke-width="3" opacity="0.6"/>')
    write("lumen-4", W, H, "".join(defs), "".join(b))
