"""Environment-led mock artworks: neon street and paper-cut mountains."""
from __future__ import annotations

import random

from common import dot, lin, mix, rad, write


# ---------------------------------------------------------------------------
# 1. Neon street in the rain (9:16, 736 x 1312)
# ---------------------------------------------------------------------------
def _glyph_rows(x, y, w, rows, color, rng, cell=34, gap=14):
    out = []
    for r in range(rows):
        yy = y + r * (cell + gap)
        k = rng.choice([2, 3, 3])
        seg = (w - 28) / k
        for j in range(k):
            if rng.random() < 0.12:
                continue
            bx = x + 14 + j * seg
            bw = seg - 8
            bh = rng.choice([7, 9, 11])
            by = yy + (cell - bh) / 2 + rng.uniform(-3, 3)
            out.append(f'<rect x="{bx:.1f}" y="{by:.1f}" width="{bw:.1f}" height="{bh}" rx="2" fill="{color}"/>')
    return "".join(out)


def neon():
    specs = [
        {
            "sky": ("#070d1c", "#17132e", "#050a13"),
            "a": ("#2fd4c6", "#0c7d85"), "b": ("#ffb15c", "#dc6d2a"), "c": ("#ff708f", "#a83766"),
            "wall": "#0b1320", "wall2": "#080f19", "accent": "#ffb15c", "dx": 0,
            "rain": 78, "umbrella": "#0d141e", "flip": False,
        },
        {
            "sky": ("#090f1e", "#281a33", "#070b14"),
            "a": ("#ff9770", "#bd5438"), "b": ("#5cc8ff", "#2476ad"), "c": ("#ffe08a", "#bf9c42"),
            "wall": "#0d1424", "wall2": "#080d1a", "accent": "#ff9770", "dx": 44,
            "rain": 92, "umbrella": "#171018", "flip": True,
        },
        {
            "sky": ("#07131b", "#122734", "#050b11"),
            "a": ("#b7e36b", "#669633"), "b": ("#ff7a59", "#ba452d"), "c": ("#56d4e0", "#27838f"),
            "wall": "#0a1820", "wall2": "#07121a", "accent": "#b7e36b", "dx": -26,
            "rain": 66, "umbrella": "#0b131c", "flip": False,
        },
        {
            "sky": ("#0e0b1a", "#291638", "#060911"),
            "a": ("#ffb454", "#c97428"), "b": ("#9d8cff", "#5748b8"), "c": ("#4fe0c0", "#1d8f82"),
            "wall": "#110e20", "wall2": "#0a0815", "accent": "#ffb454", "dx": 18,
            "rain": 104, "umbrella": "#13101f", "flip": True,
        },
    ]
    W, H = 736, 1312
    for i, sp in enumerate(specs):
        rng = random.Random(700 + i * 31)
        defs = [
            lin("sky", 0, 0, 0, 1, [(0, sp["sky"][0]), (0.55, sp["sky"][1]), (1, sp["sky"][2])]),
            lin("street", 0, 0, 0, 1, [(0, "#0c1522"), (0.5, "#0a121d"), (1, "#070c14")]),
            lin("signA", 0, 0, 1, 1, [(0, sp["a"][0]), (1, sp["a"][1])]),
            lin("signB", 0, 0, 1, 1, [(0, sp["b"][0]), (1, sp["b"][1])]),
            lin("signC", 0, 0, 1, 1, [(0, sp["c"][0]), (1, sp["c"][1])]),
            lin("glowA", 0, 0, 0, 1, [(0, sp["a"][0], 0.42), (1, sp["a"][0], 0.0)]),
            lin("glowB", 0, 0, 0, 1, [(0, sp["b"][0], 0.4), (1, sp["b"][0], 0.0)]),
            lin("glowC", 0, 0, 0, 1, [(0, sp["c"][0], 0.34), (1, sp["c"][0], 0.0)]),
            rad("lamp", 0.5, 0.5, 0.5, [(0, sp["b"][0], 0.6), (0.4, sp["b"][0], 0.2), (1, sp["b"][0], 0)]),
            rad("vig", 0.5, 0.46, 0.78, [(0, "#000000", 0), (0.6, "#000000", 0), (1, "#02050a", 0.7)]),
        ]
        b = [f'<rect width="{W}" height="{H}" fill="url(#sky)"/>']
        # distant towers
        for (x, y, w, h) in [(250, 420, 62, 420), (316, 470, 54, 370), (372, 390, 70, 450), (446, 500, 50, 340)]:
            b.append(f'<rect x="{x}" y="{y}" width="{w}" height="{h}" fill="#0a1220" opacity="0.9"/>')
            for wy in range(y + 22, min(860, y + h), 36):
                for wx in range(x + 10, x + w - 8, 18):
                    if rng.random() < 0.4:
                        col = rng.choice([sp["b"][0], sp["a"][0], "#f6e3b4"])
                        b.append(f'<rect x="{wx}" y="{wy}" width="6" height="10" fill="{col}" opacity="0.55"/>')
        # buildings with perspective
        b.append(f'<path d="M 0 140 L 252 262 L 252 900 L 0 1080 Z" fill="{sp["wall"]}"/>')
        b.append(f'<path d="M 736 112 L 500 254 L 500 900 L 736 1062 Z" fill="{sp["wall2"]}"/>')
        # windows on walls
        for r in range(7):
            for c in range(2):
                wx = 28 + c * 74 + (rng.uniform(-4, 4))
                wy = 240 + r * 82
                lit = rng.random() < 0.45
                col = sp["b"][0] if lit else "#152033"
                b.append(f'<rect x="{wx}" y="{wy}" width="40" height="54" rx="3" fill="{col}" opacity="{0.42 if lit else 0.8}"/>')
        for r in range(7):
            for c in range(2):
                wx = 566 + c * 68 + rng.uniform(-4, 4)
                wy = 236 + r * 82
                lit = rng.random() < 0.45
                col = sp["a"][0] if lit else "#14202f"
                b.append(f'<rect x="{wx}" y="{wy}" width="36" height="50" rx="3" fill="{col}" opacity="{0.4 if lit else 0.8}"/>')
        # street
        b.append(f'<path d="M 252 858 L 500 858 L 736 1312 L 0 1312 Z" fill="url(#street)"/>')
        b.append('<path d="M 262 870 L 100 1312 M 490 870 L 640 1312" stroke="#2a3a4f" stroke-width="4" opacity="0.5"/>')
        # reflections on wet street
        b.append(f'<path d="M 126 950 L 160 950 L 232 1312 L 76 1312 Z" fill="url(#glowA)"/>')
        b.append(f'<path d="M 536 960 L 646 960 L 700 1312 L 520 1312 Z" fill="url(#glowB)"/>')
        b.append(f'<path d="M 600 1040 L 664 1040 L 690 1312 L 590 1312 Z" fill="url(#glowC)"/>')
        b.append(f'<path d="M 300 920 L 372 920 L 396 1312 L 270 1312 Z" fill="url(#glowC)" opacity="0.55"/>')
        for _ in range(26):
            rx, ry = rng.uniform(30, 706), rng.uniform(940, 1296)
            rw = rng.uniform(18, 84)
            col = rng.choice([sp["a"][0], sp["b"][0], sp["c"][0], "#ffffff"])
            b.append(f'<rect x="{rx - rw / 2:.1f}" y="{ry:.1f}" width="{rw:.1f}" height="{rng.uniform(2, 4):.1f}" rx="2" fill="{col}" opacity="{rng.uniform(0.08, 0.28):.2f}"/>')
        # sign helper: glow layers + panel + glyphs
        def sign(x, y, w, h, grad, glow, rows, col="signA", rng=rng, rx=10):
            out = [f'<rect x="{x - 22}" y="{y - 22}" width="{w + 44}" height="{h + 44}" rx="{rx + 14}" fill="url(#{glow})" opacity="0.55"/>',
                   f'<rect x="{x - 8}" y="{y - 8}" width="{w + 16}" height="{h + 16}" rx="{rx + 6}" fill="{glow}" opacity="0.28"/>',
                   f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="{rx}" fill="url(#{grad})"/>',
                   f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="{rx}" fill="none" stroke="#ffffff" stroke-width="1.5" opacity="0.28"/>']
            if rows:
                out.append(_glyph_rows(x, y + 22, w, rows, "#081019", rng, cell=min(34, (h - 44) // max(1, rows) - 8), gap=12))
            return "".join(out)

        b.append(sign(92, 286, 92, 326, "signA", "glowA", 5))
        b.append(sign(536, 292, 132, 78, "signB", "glowB", 2, rng=random.Random(900 + i)))
        b.append(sign(328, 304, 76, 76, "signC", "glowC", 1, rng=random.Random(901 + i)))
        b.append(sign(594, 470, 66, 228, "signC", "glowC", 4))
        b.append(sign(48, 690, 112, 68, "signB", "glowB", 2))
        # lamp post + glow
        lx = 664 if not sp["flip"] else 72
        ly = 742
        b.append(f'<path d="M {lx} 1312 L {lx} {ly} C {lx} {ly - 40} {lx + 34} {ly - 40} {lx + 34} {ly - 14}" stroke="#263242" stroke-width="9" fill="none" stroke-linecap="round"/>')
        b.append(dot(lx + 34, ly - 6, 150, "url(#lamp)"))
        b.append(dot(lx + 34, ly - 8, 13, "#fff2d6"))
        # umbrella figure
        fx = 360 + sp["dx"]
        base = 1216
        head_y = base - 262
        b.append(f'<ellipse cx="{fx}" cy="{base + 2}" rx="112" ry="16" fill="#000000" opacity="0.45"/>')
        # legs
        b.append(f'<path d="M {fx - 34} {base - 150} L {fx - 26} {base - 8} L {fx + 4} {base - 8} L {fx - 2} {base - 150} Z" fill="#0c121b"/>')
        b.append(f'<path d="M {fx + 2} {base - 150} L {fx + 16} {base - 8} L {fx + 46} {base - 8} L {fx + 30} {base - 150} Z" fill="#0b1018"/>')
        # coat
        b.append(f'<path d="M {fx - 76} {base - 250} C {fx - 82} {base - 200} {fx - 84} {base - 150} {fx - 72} {base - 122} L {fx + 72} {base - 122} C {fx + 84} {base - 160} {fx + 80} {base - 214} {fx + 70} {base - 252} C {fx + 30} {base - 272} {fx - 36} {base - 272} {fx - 76} {base - 250} Z" fill="#111a26"/>')
        b.append(f'<path d="M {fx - 20} {base - 258} L {fx} {base - 210} L {fx + 20} {base - 258} C {fx + 8} {base - 250} {fx - 8} {base - 250} {fx - 20} {base - 258} Z" fill="#d9d2c3" opacity="0.75"/>')
        b.append(f'<path d="M {fx - 73} {base - 236} C {fx - 82} {base - 190} {fx - 80} {base - 150} {fx - 70} {base - 126}" stroke="{sp["accent"]}" stroke-width="5" fill="none" opacity="0.5" stroke-linecap="round"/>')
        # head
        b.append(dot(fx, head_y, 30, "#171d26"))
        b.append(f'<path d="M {fx - 28} {head_y + 2} C {fx - 34} {head_y + 24} {fx - 26} {head_y + 46} {fx - 10} {head_y + 54}" stroke="{sp["accent"]}" stroke-width="4" fill="none" opacity="0.45" stroke-linecap="round"/>')
        # umbrella
        ux, uy = fx + 6, base - 336
        b.append(f'<path d="M {ux - 4} {uy + 40} L {ux - 4} {base - 250}" stroke="#2c3646" stroke-width="6" stroke-linecap="round"/>')
        b.append(f'<path d="M {ux - 4} {uy + 40} C {ux - 26} {uy + 40} {ux - 26} {uy + 64} {ux - 8} {uy + 66}" stroke="#2c3646" stroke-width="6" fill="none" stroke-linecap="round"/>')
        b.append(f'<path d="M {ux - 136} {uy + 20} C {ux - 112} {uy - 86} {ux + 104} {uy - 86} {ux + 136} {uy + 20} C {ux + 88} {uy - 6} {ux + 42} {uy - 2} {ux} {uy + 12} C {ux - 42} {uy - 2} {ux - 88} {uy - 6} {ux - 136} {uy + 20} Z" fill="{sp["umbrella"]}"/>')
        b.append(f'<path d="M {ux - 136} {uy + 20} C {ux - 112} {uy - 86} {ux + 104} {uy - 86} {ux + 136} {uy + 20}" stroke="{sp["accent"]}" stroke-width="4" fill="none" opacity="0.6"/>')
        b.append(f'<path d="M {ux} {uy - 62} L {ux} {uy - 92}" stroke="{sp["accent"]}" stroke-width="5" stroke-linecap="round"/>')
        for rx in (-76, 0, 76):
            b.append(f'<path d="M {ux} {uy + 10} C {ux + rx * 0.3} {uy - 20} {ux + rx * 0.8} {uy - 24} {ux + rx} {uy - 4}" stroke="#ffffff" stroke-width="2" fill="none" opacity="0.12"/>')
        # rain
        for _ in range(sp["rain"]):
            rx, ry = rng.uniform(-20, W + 20), rng.uniform(0, H - 140)
            ln = rng.uniform(16, 42)
            col = rng.choice(["#d8ecff", "#ffffff", sp["b"][0]])
            b.append(f'<path d="M {rx:.1f} {ry:.1f} L {rx - ln * 0.32:.1f} {ry + ln:.1f}" stroke="{col}" stroke-width="{rng.uniform(1.1, 2.2):.1f}" opacity="{rng.uniform(0.08, 0.3):.2f}" stroke-linecap="round"/>')
        b.append(f'<rect width="{W}" height="{H}" fill="url(#vig)"/>')
        write(f"neon-{i + 1}", W, H, "".join(defs), "".join(b))


# ---------------------------------------------------------------------------
# 2. Paper-cut mountain ranges (16:9, 1280 x 704)
# ---------------------------------------------------------------------------
def _smooth_ridge(points, bottom):
    d = [f"M {points[0][0]:.1f} {points[0][1]:.1f}"]
    n = len(points)
    for i in range(n - 1):
        p0 = points[max(i - 1, 0)]
        p1 = points[i]
        p2 = points[i + 1]
        p3 = points[min(i + 2, n - 1)]
        c1 = (p1[0] + (p2[0] - p0[0]) / 6, p1[1] + (p2[1] - p0[1]) / 6)
        c2 = (p2[0] - (p3[0] - p1[0]) / 6, p2[1] - (p3[1] - p1[1]) / 6)
        d.append(f"C {c1[0]:.1f} {c1[1]:.1f} {c2[0]:.1f} {c2[1]:.1f} {p2[0]:.1f} {p2[1]:.1f}")
    d.append(f"L {points[-1][0]:.1f} {bottom + 40} L {points[0][0]:.1f} {bottom + 40} Z")
    return " ".join(d)


def mountain():
    specs = [
        {
            "sky": [("#f4e7d4", "#d8e0d8", "#adc6c5")], "sun": ("#fff6e2", "#f4c98f", 0.92), "pos": (934, 188, 66),
            "ridges": ["#c9d7d3", "#b0c6c2", "#93afad", "#759596", "#537a7d", "#345b60", "#1d3f46"],
            "mist": "#ffffff", "bird": "#35565a", "warm": "#ffd8a8",
        },
        {
            "sky": [("#27385c", "#77638a", "#e7a276")], "sun": ("#ffe9c9", "#f08c50", 0.95), "pos": (318, 222, 78),
            "ridges": ["#a094ae", "#857a9c", "#6a658d", "#505880", "#384873", "#243660", "#15254a"],
            "mist": "#ffd2b0", "bird": "#1c2440", "warm": "#ffb587",
        },
        {
            "sky": [("#e9efe6", "#c9d8cb", "#a0bbae")], "sun": ("#ffffff", "#ece4c7", 0.9), "pos": (766, 176, 58),
            "ridges": ["#cbd9cc", "#b3c7ba", "#96b0a4", "#789a8e", "#597e75", "#3c625c", "#234943"],
            "mist": "#f8fbf4", "bird": "#2e4f48", "warm": "#f6efd9",
        },
    ]
    W, H = 1280, 704
    for i, sp in enumerate(specs):
        rng = random.Random(1300 + i * 41)
        sx, sy, sr = sp["pos"]
        defs = [
            lin("sky", 0, 0, 0, 1, [(0, sp["sky"][0][0]), (0.58, sp["sky"][0][1]), (1, sp["sky"][0][2])]),
            rad("sun", 0.5, 0.5, 0.5, [(0, sp["sun"][0], sp["sun"][2]), (0.62, sp["sun"][1], sp["sun"][2] * 0.9), (1, sp["sun"][1], 0)]),
            rad("halo", 0.5, 0.5, 0.5, [(0, sp["warm"], 0.34), (0.55, sp["warm"], 0.1), (1, sp["warm"], 0)]),
        ]
        b = [f'<rect width="{W}" height="{H}" fill="url(#sky)"/>']
        b.append(dot(sx, sy, sr * 3.4, "url(#halo)"))
        b.append(dot(sx, sy, sr, "url(#sun)"))
        b.append(f'<circle cx="{sx}" cy="{sy}" r="{sr}" fill="none" stroke="#ffffff" stroke-width="2" opacity="0.25"/>')
        # soft cloud bands
        for k in range(4):
            cy = 130 + k * 62 + rng.uniform(-16, 16)
            cw = rng.uniform(300, 620)
            cx = rng.uniform(80, W - 120)
            b.append(f'<rect x="{cx:.0f}" y="{cy:.0f}" width="{cw:.0f}" height="{rng.uniform(8, 16):.0f}" rx="8" fill="{sp["warm"]}" opacity="{rng.uniform(0.10, 0.24):.2f}"/>')
        # ridges, far to near
        n_layers = len(sp["ridges"])
        for li, col in enumerate(sp["ridges"]):
            base = 318 + li * 50
            amp = 92 + li * 14
            pts = []
            x = -60.0
            phase = rng.uniform(0, 6.28)
            freq = rng.uniform(0.006, 0.010) + li * 0.0012
            while x <= W + 60:
                y = base - amp * (0.5 + 0.5 * __import__("math").sin(x * freq + phase + li * 1.7)) - rng.uniform(0, 30)
                pts.append((x, y))
                x += rng.uniform(78, 124)
            path = _smooth_ridge(pts, 720)
            b.append(f'<path d="{path}" transform="translate(0 9)" fill="#0c1c20" opacity="0.14"/>')
            b.append(f'<path d="{path}" fill="{col}"/>')
            # subtle paper edge highlight
            edge = " ".join(
                (f"M {pts[0][0]:.1f} {pts[0][1]:.1f}" if k == 0 else f"L {p[0]:.1f} {p[1]:.1f}")
                for k, p in enumerate(pts))
            b.append(f'<path d="{edge}" fill="none" stroke="#ffffff" stroke-width="2" opacity="0.18"/>')
            # mist band after this layer
            mid = mix(sp["mist"], col, 0.2)
            defs.append(lin(f"mist{li}", 0, 0, 0, 1, [(0, mid, 0.0), (0.48, mid, 0.46), (1, mid, 0.0)]))
            b.append(f'<rect x="0" y="{base - 6}" width="{W}" height="{86 + li * 5}" fill="url(#mist{li})"/>')
            # a few pine silhouettes on nearer layers
            if li >= 4:
                for _ in range(7 + li * 2):
                    px = rng.uniform(30, W - 30)
                    py = base + rng.uniform(-4, 34)
                    ph = rng.uniform(16, 34) + li * 3
                    b.append(f'<path d="M {px:.1f} {py - ph:.1f} L {px + ph * 0.3:.1f} {py:.1f} L {px - ph * 0.3:.1f} {py:.1f} Z" fill="{mix(col, "#04141a", 0.3)}" opacity="0.85"/>')
        # birds
        for _ in range(5 + i):
            bx, by = rng.uniform(200, 1080), rng.uniform(90, 250)
            s = rng.uniform(6, 12)
            b.append(f'<path d="M {bx - s:.1f} {by:.1f} Q {bx - s * 0.4:.1f} {by - s * 0.7:.1f} {bx:.1f} {by:.1f} Q {bx + s * 0.4:.1f} {by - s * 0.7:.1f} {bx + s:.1f} {by:.1f}" stroke="{sp["bird"]}" stroke-width="2.2" fill="none" opacity="0.6" stroke-linecap="round"/>')
        # top & bottom gentle vignette
        defs.append(lin("vigT", 0, 0, 0, 1, [(0, "#000000", 0.18), (0.3, "#000000", 0.0)]))
        defs.append(lin("vigB", 0, 0, 0, 1, [(0.7, "#000000", 0.0), (1, "#06101a", 0.3)]))
        b.append(f'<rect width="{W}" height="{H}" fill="url(#vigT)"/>')
        b.append(f'<rect width="{W}" height="{H}" fill="url(#vigB)"/>')
        write(f"mountain-{i + 1}", W, H, "".join(defs), "".join(b))
