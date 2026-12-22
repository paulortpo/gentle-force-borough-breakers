"""Build the README screenshots and the animated trailer from raw browser captures."""
import os, glob
from PIL import Image

CAP = "media/captures"
SHOTS = "media/screenshots"
os.makedirs(SHOTS, exist_ok=True)

def crop_game(path):
    """Crop the 16:9 game area from a browser canvas capture (handles any viewport aspect)."""
    im = Image.open(path).convert("RGB")
    w, h = im.size
    s = min(w / 480.0, h / 270.0)
    dw, dh = round(480 * s), round(270 * s)
    dx, dy = (w - dw) // 2, (h - dh) // 2
    return im.crop((dx, dy, dx + dw, dy + dh))

# ---------------- screenshots (2x nearest upscale, crisp pixel art) ----------------
STILLS = [
    ("v2_title.png", "01_title.png"),
    ("w_select.png", "02_character_select.png"),
    ("w_play3.png", "03_level1_bronx.png"),
    ("v3_boss_fight.png", "04_boss_bronx.png"),
    ("shot_level8.png", "05_level8_lab.png"),
    ("shot_boss10.png", "06_boss_kingpin.png"),
    ("w_clear2.png", "07_level_clear.png"),
    ("shot_victory.png", "08_victory.png"),
    ("w_ranking2.png", "09_ranking.png"),
    ("w_logros.png", "10_achievements.png"),
    ("w_help0.png", "11_how_to_play.png"),
    ("w_story1b.png", "12_story.png"),
    ("v2_story5.png", "13_story_callsign.png"),
    ("dg1.png", "14_aim_up.png"),
    ("u1.png", "19_aim_vertical.png"),
    ("w_help1.png", "15_help_arsenal.png"),
    ("w_help3.png", "16_help_heroes.png"),
    ("w_levels0.png", "17_level_select.png"),
    ("w_credits1.png", "18_credits.png"),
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
    ("tr_title", 10), ("tr_story", 14), ("tr_story2", 12), ("tr_select", 10),
    ("tr_l1", 30), ("tr_boss1", 22), ("tr_clear", 14), ("tr_help", 8),
    ("tr_levels", 8), ("tr_credits", 8), ("tr_win", 10),
]
frames = []
for prefix, n in CLIPS:
    for i in range(n):
        p = os.path.join(CAP, f"{prefix}_{i:03d}.png")
        if not os.path.exists(p):
            print("missing frame", p); continue
        im = crop_game(p).resize((400, 225), Image.LANCZOS)
        frames.append(im)
print("trailer frames:", len(frames))
if frames:
    # shared palette for a clean, compact gif
    pal = frames[0].quantize(colors=96, method=Image.Quantize.MEDIANCUT)
    pframes = [f.quantize(palette=pal, dither=Image.Dither.NONE) for f in frames]
    gif = os.path.join("media", "trailer.gif")
    pframes[0].save(gif, save_all=True, append_images=pframes[1:], duration=100, loop=0, optimize=True, disposal=2)
    print("trailer.gif", os.path.getsize(gif) // 1024, "KB")
    webp = os.path.join("media", "trailer.webp")
    frames[0].save(webp, save_all=True, append_images=frames[1:], duration=100, loop=0, quality=72, method=4)
    print("trailer.webp", os.path.getsize(webp) // 1024, "KB")
    # contact sheet for a quick visual check
    idx = [2, 16, 30, 42, 52, 68, 84, 96, 110, 120, 130, 140]
    sheet = Image.new("RGB", (480 * 3 // 2 * 2, 270 * 2), (10, 10, 20))
    sheet = Image.new("RGB", (480 * 3, 270 * 4), (10, 10, 20))
    for k, i in enumerate(idx[:12]):
        if i < len(frames):
            sheet.paste(frames[i].resize((480, 270), Image.LANCZOS), ((k % 3) * 480, (k // 3) * 270))
    sheet.save(os.path.join(CAP, "trailer_contact.png"))
