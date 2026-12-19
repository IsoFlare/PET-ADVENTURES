"""Builds the logo, icon, rarity icons and showcase image.
Needs Pillow and the raw renders from render_preview (see render_preview.rs)."""
import math, random, sys
from PIL import Image, ImageDraw, ImageFont, ImageFilter

OUT = sys.argv[1] if len(sys.argv) > 1 else "docs/images"
RENDERS = sys.argv[2] if len(sys.argv) > 2 else "/tmp/renders"
BOLD = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf"
REG = "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
ORANGE, CYAN, PURPLE = (255, 138, 31), (47, 214, 232), (176, 108, 242)
CHAR, EDGE = (18, 20, 26), (46, 51, 64)
RARITY = {"common": (200, 204, 210), "rare": (79, 156, 240), "epic": (176, 108, 242), "legendary": (255, 197, 61)}

def notched(d, x0, y0, x1, y1, col, k=1):
    d.rectangle([x0, y0 + k, x1 - 1, y1 - 1 - k], fill=col)
    d.rectangle([x0 + k, y0, x1 - 1 - k, y1 - 1], fill=col)

def star(d, cx, cy, r, col):
    d.rectangle([cx, cy - r, cx, cy + r], fill=col)
    d.rectangle([cx - r, cy, cx + r, cy], fill=col)
    if r >= 2:
        d.rectangle([cx - 1, cy - 1, cx + 1, cy + 1], fill=col)

def icon(size=256, bg=True):
    g = 32
    im = Image.new("RGBA", (g, g), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    if bg:
        notched(d, 0, 0, g, g, EDGE, 3)
        notched(d, 1, 1, g - 1, g - 1, CHAR, 3)
    light, base, dark = (255, 182, 96), ORANGE, (206, 98, 12)
    for box in [(4, 11, 9, 17), (9, 6, 14, 12), (18, 6, 23, 12), (23, 11, 28, 17)]:
        notched(d, *box, dark)
        notched(d, box[0], box[1], box[2], box[3] - 1, base)
        d.rectangle([box[0] + 1, box[1] + 1, box[0] + 2, box[1] + 1], fill=light)
    notched(d, 9, 16, 23, 27, dark, 2)
    notched(d, 9, 16, 23, 26, base, 2)
    notched(d, 12, 14, 20, 17, base, 1)
    d.rectangle([11, 17, 14, 17], fill=light)
    star(d, 26, 5, 2, CYAN)
    star(d, 5, 26, 1, PURPLE)
    return im.resize((size, size), Image.NEAREST)

def wordmark(w=1900, h=420):
    im = Image.new("RGBA", (w, h), (0, 0, 0, 0))
    ImageDraw.Draw(im).rounded_rectangle([0, 0, w - 1, h - 1], radius=36, fill=(12, 14, 18, 255), outline=EDGE + (255,), width=4)
    ic = icon(340)
    im.alpha_composite(ic, (30, 40))
    d = ImageDraw.Draw(im)
    f = ImageFont.truetype(BOLD, 128)
    fs = ImageFont.truetype(REG, 44)
    x = 410
    d.text((x, 80), "PET", font=f, fill=ORANGE)
    pw = d.textlength("PET ", font=f)
    d.text((x + pw, 80), "ADVENTURES", font=f, fill=(237, 238, 242))
    d.rectangle([x, 250, x + 1060, 256], fill=ORANGE)
    d.text((x, 280), "Small Companions. Big Adventures.", font=fs, fill=CYAN)
    return im

def gem(col, size=128, tier=1):
    g = 16
    im = Image.new("RGBA", (g, g), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    dark = tuple(int(c * 0.55) for c in col)
    light = tuple(min(255, int(c + (255 - c) * 0.55)) for c in col)
    notched(d, 3, 3, 13, 13, dark, 2)
    notched(d, 4, 4, 12, 12, col, 2)
    d.rectangle([5, 5, 7, 5], fill=light)
    d.rectangle([5, 6, 5, 7], fill=light)
    if tier >= 2: star(d, 8, 8, 2, light)
    if tier >= 3: star(d, 13, 2, 1, (255, 255, 255)); star(d, 2, 13, 1, (255, 255, 255))
    return im.resize((size, size), Image.NEAREST)

def collection_icon(size=128):
    g = 16
    im = Image.new("RGBA", (g, g), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    for i, c in enumerate([PURPLE, CYAN, ORANGE]):
        notched(d, 1 + i * 3, 2 + i, 7 + i * 3, 12 + i, tuple(int(v * 0.6) for v in c), 1)
        notched(d, 2 + i * 3, 3 + i, 6 + i * 3, 11 + i, c, 1)
    star(d, 12, 3, 1, (255, 255, 255))
    return im.resize((size, size), Image.NEAREST)

def showcase(names, W=1920, H=1280):
    S = 640
    def load(n):
        im = Image.frombytes("RGBA", (S, S), open(f"{RENDERS}/{n}_baby_front.rgba", "rb").read())
        return im.crop(im.getbbox())
    random.seed(7)
    bg = Image.new("RGB", (W, H)); px = bg.load()
    for y in range(H):
        t = y / H
        for x in range(W):
            px[x, y] = (int(14 + 30 * t + 10 * math.sin(x / 400)), int(10 + 22 * t), int(40 + 36 * (1 - t) + 40 * t))
    bg = bg.convert("RGBA")
    glow = Image.new("RGBA", (W, H), (0, 0, 0, 0)); gd = ImageDraw.Draw(glow)
    for c, (x, y, r) in [(ORANGE, (300, 180, 260)), (CYAN, (1600, 260, 300)), (PURPLE, (1000, 1100, 420))]:
        gd.ellipse([x - r, y - r, x + r, y + r], fill=c + (60,))
    bg = Image.alpha_composite(bg, glow.filter(ImageFilter.GaussianBlur(120)))
    d = ImageDraw.Draw(bg)
    for _ in range(260):
        x, y = random.randrange(W), random.randrange(H); s = random.choice([1, 1, 2, 3])
        d.rectangle([x, y, x + s, y + s], fill=(255, 255, 255, random.randint(90, 230)))
    for _ in range(14):
        x, y = random.randrange(W), random.randrange(H // 2); s = random.choice([6, 8])
        d.polygon([(x, y - s), (x + s // 3, y - s // 3), (x + s, y), (x + s // 3, y + s // 3), (x, y + s), (x - s // 3, y + s // 3), (x - s, y), (x - s // 3, y - s // 3)], fill=(255, 233, 160, 200))
    fb, ft = ImageFont.truetype(BOLD, 44), ImageFont.truetype(BOLD, 72)
    fs = ImageFont.truetype(REG, 26)
    rar = {"fluffy": "common", "spark": "common", "mossy": "common", "ember": "rare", "glacier": "rare", "shadow": "rare", "nova": "epic", "astral": "legendary", "phoenix": "legendary"}
    d.text((W // 2, 70), "PET ADVENTURES", font=ft, fill=ORANGE, anchor="mm")
    d.text((W // 2, 125), "Small Companions. Big Adventures.", font=fs, fill=CYAN, anchor="mm")
    cw, ch = W // 3, (H - 170) // 3
    for i, n in enumerate(names):
        cx = (i % 3) * cw + cw // 2; cy = 170 + (i // 3) * ch; base = cy + ch - 95
        rc = RARITY[rar[n]]
        lay = Image.new("RGBA", (W, H), (0, 0, 0, 0)); ImageDraw.Draw(lay).ellipse([cx - 130, base - 300, cx + 130, base - 40], fill=rc + (46,))
        bg = Image.alpha_composite(bg, lay.filter(ImageFilter.GaussianBlur(28)))
        pl = Image.new("RGBA", (W, H), (0, 0, 0, 0)); pd = ImageDraw.Draw(pl)
        pd.ellipse([cx - 150, base - 25, cx + 150, base + 25], fill=(20, 22, 34, 215), outline=rc + (255,), width=3)
        pd.ellipse([cx - 120, base - 14, cx + 120, base + 14], fill=rc + (45,))
        bg = Image.alpha_composite(bg, pl)
        im = load(n); k = min(290 / im.width, 270 / im.height)
        im = im.resize((int(im.width * k), int(im.height * k)), Image.LANCZOS)
        sh = Image.new("RGBA", (W, H), (0, 0, 0, 0)); ImageDraw.Draw(sh).ellipse([cx - min(im.width // 2, 80), base - 10, cx + min(im.width // 2, 80), base + 12], fill=(0, 0, 0, 120))
        bg = Image.alpha_composite(bg, sh.filter(ImageFilter.GaussianBlur(5)))
        bg.alpha_composite(im, (cx - im.width // 2, base + 4 - im.height))
        d = ImageDraw.Draw(bg)
        d.text((cx, base + 62), n.upper(), font=fb, fill=(237, 238, 242), anchor="mm")
    return bg.convert("RGB")

def stage_strip(names, tag_list=("baby", "growing", "best"), S=640):
    cell = 300
    W, H = cell * 3 + 40, cell + 60
    out = Image.new("RGBA", (W, H), (18, 20, 26, 255))
    d = ImageDraw.Draw(out)
    f = ImageFont.truetype(BOLD, 26)
    return out

if __name__ == "__main__":
    import os
    os.makedirs(OUT, exist_ok=True)
    icon(256).save(f"{OUT}/icon.png")
    icon(512, bg=False).save(f"{OUT}/logo_mark.png")
    wordmark().save(f"{OUT}/logo.png")
    collection_icon().save(f"{OUT}/collection_icon.png")
    for i, (k, c) in enumerate(RARITY.items()):
        gem(c, tier=i).save(f"{OUT}/rarity_{k}.png")
    names = ["fluffy", "spark", "mossy", "ember", "glacier", "shadow", "nova", "astral", "phoenix"]
    showcase(names).save(f"{OUT}/showcase_all_companions.png")
    # one preview per companion, tight crop on a transparent background
    for n in names:
        im = Image.frombytes("RGBA", (640, 640), open(f"{RENDERS}/{n}_baby_front.rgba", "rb").read())
        im = im.crop(im.getbbox()); k = 480 / max(im.size)
        im = im.resize((max(1, int(im.width * k)), max(1, int(im.height * k))), Image.LANCZOS)
        canvas = Image.new("RGBA", (512, 512), (0, 0, 0, 0)); canvas.alpha_composite(im, ((512 - im.width) // 2, (512 - im.height) // 2))
        canvas.save(f"{OUT}/preview_{n}.png")
    print("ok")
