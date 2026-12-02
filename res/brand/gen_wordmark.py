#!/usr/bin/env python3
"""The Taunus Linux wordmark (Inter Display semibold, the system font) at the sizes in this directory:
taunus-linux-wordmark-W.png (light text, transparent) and taunus-linux-wordmark-dark-bg-W.png (on the dark
background, 12.5 % margin). Run from the repository root: python3 res/brand/gen_wordmark.py"""
from PIL import Image, ImageDraw, ImageFont

FONT = "libs/ui/theme/slint/fonts/InterVariable.ttf"
TEXT = "Taunus Linux"
INK = (236, 238, 242)
BG = (15, 16, 20)

def text(width):
    # render big, then scale to the width
    f = ImageFont.truetype(FONT, 1000)
    f.set_variation_by_axes([32, 600])
    l, t, r, b = f.getbbox(TEXT)
    a = Image.new("L", (r - l, b - t), 0)
    ImageDraw.Draw(a).text((-l, -t), TEXT, font=f, fill=255)
    return a.resize((width, max(1, round(a.height * width / a.width))), Image.LANCZOS)

for w in (128, 256, 512, 1024, 2048, 4096):
    a = text(w)
    img = Image.new("RGBA", a.size, INK + (0,))
    img.putalpha(a)
    img.save(f"res/brand/taunus-linux-wordmark-{w}.png")
    pad = w // 8
    a = text(w - 2 * pad)
    img = Image.new("RGB", (w, a.height + 2 * pad), BG)
    img.paste(Image.new("RGB", a.size, INK), (pad, pad), a)
    img.save(f"res/brand/taunus-linux-wordmark-dark-bg-{w}.png")
    print(w)
