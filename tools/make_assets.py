#!/usr/bin/env python3
"""Generate print.png and demo.gif (PIL only, offline, deterministic)."""
import math, os
from PIL import Image, ImageDraw, ImageFont
ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
ACCENT = "#fca5a5"; ACCENT2 = "#fbbf24"; TITLE = "ARA 1419 · Near-Earth Asteroid Tracker"; SUB = "Approach corridor — distance in lunar distances (log scale)"; HERO = "corridor"
ROWS = [('2026 XA1', 0.62), ('2026 YB7', 2.4), ('2027 AC3', 8.9), ('2026 ZK2', 18.5)]
def font(size, bold=False):
    p = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
    return ImageFont.truetype(p, size) if os.path.exists(p) else ImageFont.load_default()
def hx(c): return tuple(int(c[i:i+2], 16) for i in (1, 3, 5))
def frame(t=0.0):
    W, H = 1200, 750
    img = Image.new("RGB", (W, H), (6, 14, 22)); d = ImageDraw.Draw(img, "RGBA")
    for y in range(H):
        d.line([(0, y), (W, y)], fill=(int(6+8*y/H), int(14+16*y/H), int(22+24*y/H)))
    d.ellipse([-180, -220, 420, 320], fill=hx(ACCENT) + (52,))
    d.ellipse([820, 420, 1360, 900], fill=hx(ACCENT2) + (42,))
    for i in range(90):
        x, y = (i*137) % W, (i*89) % H
        d.ellipse([x, y, x+3, y+3], fill=(255, 255, 255, 130))
    d.rounded_rectangle([48, 36, 620, 92], 28, fill=(255,255,255,18), outline=(255,255,255,45))
    d.text((72, 50), TITLE, font=font(26, True), fill=(235, 248, 255))
    for i, lab in enumerate(["EN", "PT", "ES"]):
        x = 930 + i*72
        d.rounded_rectangle([x, 36, x+60, 92], 28, fill=hx(ACCENT) if i == 0 else (255,255,255,20))
        d.text((x+16, 52), lab, font=font(20, True), fill=(4,18,24) if i == 0 else (220,240,250))
    d.text((52, 118), SUB, font=font(30, True), fill=(240, 250, 255))
    d.rounded_rectangle([48, 180, 760, 690], 32, fill=(255,255,255,16), outline=(255,255,255,50), width=2)
    mx = max(r[1] for r in ROWS) or 1
    if HERO == "fan":
        for i, (name, v) in enumerate(ROWS):
            cy = 280 + i*140; ln = (100 + 400*v/mx) * (0.75 + 0.25*t)
            for k in range(-3, 4):
                d.line([(150, cy), (150+ln, cy + k*ln*0.10)], fill=hx(ACCENT) + (220-abs(k)*32,), width=5)
            d.ellipse([128, cy-22, 172, cy+22], fill=hx(ACCENT2))
            d.text((170+ln, cy-12), name, font=font(20, True), fill=(238,246,255))
    elif HERO == "corridor":
        d.ellipse([110, 380, 210, 480], fill=(56,189,248)); d.text((112, 492), "Earth", font=font(19), fill=(185,210,232))
        for ld in (1, 5, 10, 20):
            x = 160 + 210*math.log10(1+ld)
            d.line([(x, 220), (x, 650)], fill=(255,255,255,50), width=2)
            d.text((x-20, 196), "%d LD" % ld, font=font(16), fill=(185,210,232))
        for i, (name, v) in enumerate(ROWS):
            x = 160 + 210*math.log10(1+v); y = 290 + i*105
            d.line([(210, 430), (x, y)], fill=hx(ACCENT) + (110,), width=3)
            r = 13 + 5*math.sin(t*6.28 + i)
            d.ellipse([x-r, y-r, x+r, y+r], fill=hx(ACCENT))
            d.text((x+24, y-12), name, font=font(20, True), fill=(238,246,255))
    elif HERO == "rings":
        cx, cy = 400, 435
        for i, (name, v) in enumerate(ROWS):
            rad = 70 + i*62
            d.ellipse([cx-rad, cy-rad, cx+rad, cy+rad], outline=hx(ACCENT) + (215,), width=int(4+12*v/mx))
            for k in range(12):
                a = k*2.4 + i + t*1.2
                x, y = cx+rad*math.cos(a), cy+rad*math.sin(a)
                d.ellipse([x-5, y-5, x+5, y+5], fill=hx(ACCENT2))
            d.text((cx+rad+16, cy-rad-10), name, font=font(19, True), fill=(238,246,255))
        d.ellipse([cx-42, cy-42, cx+42, cy+42], fill=(56,189,248))
    else:
        x = 90
        for i, (name, v) in enumerate(ROWS):
            w = 45 + 85*v/mx; y = 470 - i*14
            d.rounded_rectangle([x, y, x+w, y+105], 16, outline=hx(ACCENT), width=7)
            d.line([(x+w/2, y), (x+w/2, y+105)], fill=hx(ACCENT2), width=5)
            d.text((x, y-38), name, font=font(19, True), fill=(238,246,255))
            x += w + 24
        d.line([(70, 620), (740, 620)], fill=(255,255,255,70), width=3)
    for i, (name, v) in enumerate(ROWS):
        y = 205 + i*128
        d.rounded_rectangle([800, y, 1152, y+108], 24, fill=(255,255,255,16), outline=(255,255,255,45))
        d.text((826, y+14), name, font=font(21, True), fill=(238,246,255))
        d.text((826, y+50), ("%.2f" % v).rstrip("0").rstrip("."), font=font(34, True), fill=hx(ACCENT))
    return img
def main():
    os.makedirs(os.path.join(ROOT, "assets"), exist_ok=True)
    frame(1.0).save(os.path.join(ROOT, "assets", "print.png"))
    frames = [frame(i/11).resize((720, 450)) for i in range(12)]
    frames[0].save(os.path.join(ROOT, "assets", "demo.gif"), save_all=True,
                   append_images=frames[1:], duration=140, loop=0)
    print("assets ok")
if __name__ == "__main__":
    main()
