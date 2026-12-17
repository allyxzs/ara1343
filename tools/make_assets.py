#!/usr/bin/env python3
"""Generate logo.svg, print.png and demo.gif for ARA 1343 (PIL, offline).

The images mirror the real UI: dark premium dashboard, cyan-neon projector
beam on the left, film/people/motif constellation on the screen card.
"""
import math
import os

from PIL import Image, ImageDraw, ImageFont

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ASSETS = os.path.join(ROOT, "assets")
os.makedirs(ASSETS, exist_ok=True)

BG = (3, 19, 27)
CARD = (8, 42, 56)
CYAN = (34, 211, 238)
SKY = (125, 211, 252)
MAGENTA = (240, 171, 252)
TEXT = (236, 254, 255)
MUTED = (165, 232, 245)

# Same fictional demo constellation as src/nucleo.rs (name, kind, degree).
NODES = [
    ("Silent Orchard", "film", 3), ("The Velvet Reel", "film", 3),
    ("Midnight Tram", "film", 4), ("The Crimson Letter", "film", 3),
    ("Paper Moon Serenade", "film", 4), ("The Glass Harbor", "film", 4),
    ("Ada Vale", "person", 3), ("Marco Lume", "person", 2),
    ("Inês Prata", "person", 3), ("Tomás Rey", "person", 2),
    ("Lena Faro", "person", 2), ("Rain", "motif", 3),
    ("Mirrors", "motif", 2), ("Trains", "motif", 2),
    ("Lost letters", "motif", 2),
]
EDGES = [(6, 1), (6, 5), (6, 0), (7, 1), (7, 2), (8, 4), (8, 3), (8, 2),
         (9, 4), (9, 0), (10, 5), (10, 3), (1, 12), (5, 11), (5, 12),
         (2, 13), (2, 11), (3, 14), (4, 14), (4, 11), (0, 13)]
PATH = [8, 2, 13, 0]  # Inês Prata -> Midnight Tram -> Trains -> Silent Orchard
KIND_COLOR = {"film": CYAN, "person": SKY, "motif": MAGENTA}


def font(size, bold=False):
    name = "DejaVuSans-Bold.ttf" if bold else "DejaVuSans.ttf"
    return ImageFont.truetype(f"/usr/share/fonts/truetype/dejavu/{name}", size)


def positions(cx, cy, scale=1.0):
    pos = {}
    for kind, radius, offset in [("motif", 95, 0.4), ("film", 185, 0.0), ("person", 265, 0.25)]:
        ring = [i for i, n in enumerate(NODES) if n[1] == kind]
        ring.sort(key=lambda i: NODES[i][0])
        for j, i in enumerate(ring):
            a = offset + (j / max(1, len(ring))) * math.tau - math.pi / 2
            pos[i] = (cx + radius * scale * math.cos(a), cy + radius * 0.82 * scale * math.sin(a))
    return pos


def draw_scene(w, h, path_upto=None, beam_alpha=70):
    img = Image.new("RGB", (w, h), BG)
    d = ImageDraw.Draw(img, "RGBA")
    # header pills
    d.rounded_rectangle([36, 28, 190, 74], 23, fill=CARD, outline=CYAN)
    d.text((58, 40), "ARA 1343", font=font(22, True), fill=TEXT)
    d.rounded_rectangle([w - 250, 28, w - 36, 74], 23, fill=CARD, outline=CYAN)
    d.rounded_rectangle([w - 242, 34, w - 176, 68], 17, fill=CYAN)
    d.text((w - 226, 40), "EN", font=font(20, True), fill=(4, 34, 46))
    d.text((w - 158, 40), "PT", font=font(20, True), fill=TEXT)
    d.text((w - 92, 40), "ES", font=font(20, True), fill=TEXT)
    d.text((36, 92), "Classic Cinema Explorer", font=font(46, True), fill=TEXT)
    d.text((36, 152), "Shortest paths, hubs and curiosities across films, people and motifs.",
           font=font(21), fill=MUTED)
    # projector + beam
    py = h // 2 + 60
    d.polygon([(120, py), (330, 210), (w - 60, 210), (w - 60, h - 50), (330, h - 50)],
              fill=(34, 211, 238, beam_alpha))
    for dx in (-26, 26):
        d.ellipse([86 + dx - 30, py - 108, 86 + dx + 30, py - 48], outline=CYAN, width=5)
        d.ellipse([86 + dx - 6, py - 84, 86 + dx + 6, py - 72], fill=CYAN)
    d.ellipse([58, py - 28, 114, py + 28], fill=(165, 243, 252))
    d.ellipse([38, py - 48, 134, py + 48], outline=CYAN, width=3)
    # screen card + constellation
    d.rounded_rectangle([300, 205, w - 36, h - 36], 28, fill=(4, 24, 34, 235), outline=(103, 232, 249))
    cx, cy = (300 + w - 36) / 2, (205 + h - 36) / 2 + 16
    scale = min((w - 380) / 620, (h - 300) / 500)
    pos = positions(cx, cy, scale)
    hot = set()
    if path_upto:
        for a, b in zip(PATH[:path_upto], PATH[1:path_upto + 1]):
            hot.add((min(a, b), max(a, b)))
    for a, b in EDGES:
        is_hot = (min(a, b), max(a, b)) in hot
        d.line([pos[a], pos[b]], fill=MAGENTA if is_hot else (34, 211, 238, 110),
               width=5 if is_hot else 2)
    for i, (name, kind, degree) in enumerate(NODES):
        x, y = pos[i]
        r = (9 + degree * 2.2) * max(scale, 0.7)
        on_path = path_upto is not None and i in PATH[:path_upto + 1]
        d.ellipse([x - r, y - r, x + r, y + r], fill=KIND_COLOR[kind],
                  outline=(255, 255, 255) if on_path else TEXT, width=4 if on_path else 2)
        tw = d.textlength(name, font=font(16))
        d.text((x - tw / 2, y + r + 5), name, font=font(16), fill=(224, 247, 255))
    return img


def main():
    logo = """<svg xmlns="http://www.w3.org/2000/svg" width="256" height="256" viewBox="0 0 256 256">
<rect width="256" height="256" rx="48" fill="#03131b"/>
<polygon points="52,128 210,52 210,204" fill="#22d3ee" opacity="0.28"/>
<circle cx="52" cy="128" r="20" fill="#a5f3fc"/>
<circle cx="52" cy="128" r="30" fill="none" stroke="#22d3ee" stroke-width="5"/>
<circle cx="86" cy="66" r="24" fill="none" stroke="#67e8f9" stroke-width="6" stroke-dasharray="10 8"/>
<circle cx="150" cy="66" r="24" fill="none" stroke="#67e8f9" stroke-width="6" stroke-dasharray="10 8"/>
<circle cx="176" cy="104" r="11" fill="#22d3ee"/><circle cx="204" cy="150" r="8" fill="#f0abfc"/>
<circle cx="168" cy="178" r="9" fill="#7dd3fc"/>
<line x1="176" y1="104" x2="204" y2="150" stroke="#22d3ee" stroke-width="3"/>
<line x1="204" y1="150" x2="168" y2="178" stroke="#22d3ee" stroke-width="3"/>
</svg>
"""
    with open(os.path.join(ASSETS, "logo.svg"), "w", encoding="utf-8") as fh:
        fh.write(logo)
    draw_scene(1280, 800, path_upto=3).save(os.path.join(ASSETS, "print.png"))
    frames = [draw_scene(960, 600, path_upto=None, beam_alpha=40),
              draw_scene(960, 600, path_upto=0, beam_alpha=70),
              draw_scene(960, 600, path_upto=1, beam_alpha=90),
              draw_scene(960, 600, path_upto=2, beam_alpha=90),
              draw_scene(960, 600, path_upto=3, beam_alpha=110),
              draw_scene(960, 600, path_upto=3, beam_alpha=110)]
    frames[0].save(os.path.join(ASSETS, "demo.gif"), save_all=True,
                   append_images=frames[1:], duration=650, loop=0)
    print("assets written: logo.svg print.png demo.gif")


if __name__ == "__main__":
    main()
