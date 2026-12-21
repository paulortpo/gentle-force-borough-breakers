"""Build the README screenshots and the animated trailer from raw browser captures."""
import os, glob
from PIL import Image

CAP = "media/captures"
SHOTS = "media/screenshots"
os.makedirs(SHOTS, exist_ok=True)

def crop_game(path):
    im = Image.open(path).convert("RGB")
    w, h = im.size
    gh = round(w * 270 / 480)
    top = (h - gh) // 2
    return im.crop((0, top, w, top + gh))

# ---------------- screenshots (2x nearest upscale, crisp pixel art) ----------------
STILLS = [
    ("probe_title.png", "01_title.png"),
    ("shot_select.png", "02_character_select.png"),
    ("shot_level1.png", "03_level1_bronx.png"),
    ("shot_boss1.png", "04_boss_bronx.png"),
    ("shot_level8.png", "05_level8_lab.png"),
    ("shot_boss10.png", "06_boss_kingpin.png"),
    ("shot_clear.png", "07_level_clear.png"),
    ("shot_victory.png", "08_victory.png"),
    ("shot_ranking.png", "09_ranking.png"),
    ("shot_achievements.png", "10_achievements.png"),
    ("shot_help.png", "11_how_to_play.png"),
]
for src, dst in STILLS:
    p = os.path.join(CAP, src)
    if not os.path.exists(p):
        print("missing", p); continue
    im = crop_game(p)
    im = im.resize((im.size[0] * 2, im.size[1] * 2), Image.NEAREST)
    im.save(os.path.join(SHOTS, dst), optimize=True)
    print("screenshot", dst, im.size)

# ---------------- trailer (animated gif + webp) ----------------
CLIPS = [
    ("tr_title", 10), ("tr_select", 10), ("tr_l1", 30), ("tr_boss1", 22),
    ("tr_lab", 24), ("tr_king", 18), ("tr_win", 10),
]
frames = []
for prefix, n in CLIPS:
    for i in range(n):
        p = os.path.join(CAP, f"{prefix}_{i:03d}.png")
        if not os.path.exists(p):
            print("missing frame", p); continue
        im = crop_game(p).resize((480, 270), Image.LANCZOS)
        frames.append(im)
print("trailer frames:", len(frames))
if frames:
    # shared palette for a clean, compact gif
    pal = frames[0].quantize(colors=128, method=Image.Quantize.MEDIANCUT)
    pframes = [f.quantize(palette=pal, dither=Image.Dither.NONE) for f in frames]
    gif = os.path.join("media", "trailer.gif")
    pframes[0].save(gif, save_all=True, append_images=pframes[1:], duration=95, loop=0, optimize=True, disposal=2)
    print("trailer.gif", os.path.getsize(gif) // 1024, "KB")
    webp = os.path.join("media", "trailer.webp")
    frames[0].save(webp, save_all=True, append_images=frames[1:], duration=95, loop=0, quality=72, method=4)
    print("trailer.webp", os.path.getsize(webp) // 1024, "KB")
    # contact sheet for a quick visual check
    idx = [0, 10, 20, 35, 45, 58, 70, 82, 92, 104, 114, 123]
    sheet = Image.new("RGB", (480 * 3 // 2 * 2, 270 * 2), (10, 10, 20))
    sheet = Image.new("RGB", (480 * 3, 270 * 4), (10, 10, 20))
    for k, i in enumerate(idx[:12]):
        if i < len(frames):
            sheet.paste(frames[i], ((k % 3) * 480, (k // 3) * 270))
    sheet.save(os.path.join(CAP, "trailer_contact.png"))
