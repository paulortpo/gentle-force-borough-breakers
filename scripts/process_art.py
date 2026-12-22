"""Downscale AI-generated key art (Nano Banana 3 via Gemini web) into crisp 16-bit style PNGs for the game."""
import os
from PIL import Image

RAW = "art/raw"
OUT = "art"

# (raw file, output png, width, height, palette colors)
JOBS = [
    ("title_raw.jpeg", "title.png", 512, 288, 128),
    ("story_1_raw.jpeg", "story_1.png", 512, 288, 128),
    ("story_2_raw.jpeg", "story_2.png", 512, 288, 128),
    ("story_3_raw.jpeg", "story_3.png", 512, 288, 128),
    ("story_4_raw.jpeg", "story_4.png", 512, 288, 128),
    ("story_5_raw.jpeg", "story_5.png", 512, 288, 128),
    ("help_controls_raw.jpeg", "help_controls.png", 512, 288, 96),
    ("help_weapons_raw.jpeg", "help_weapons.png", 512, 288, 96),
    ("help_powerups_raw.jpeg", "help_powerups.png", 512, 288, 96),
    ("help_tips_raw.jpeg", "help_tips.png", 512, 288, 96),
    ("ranking_bg_raw.jpeg", "ranking_bg.png", 512, 288, 96),
    ("bg_bronx_raw.jpeg", "bg_bronx.png", 512, 288, 96),
    ("bg_rooftops_raw.jpeg", "bg_rooftops.png", 512, 288, 96),
    ("bg_subway_raw.jpeg", "bg_subway.png", 512, 288, 96),
    ("bg_precinct_raw.jpeg", "bg_precinct.png", 512, 288, 96),
    ("bg_bridge_raw.jpeg", "bg_bridge.png", 512, 288, 96),
    ("bg_winter_raw.jpeg", "bg_winter.png", 512, 288, 96),
    ("bg_warehouse_raw.jpeg", "bg_warehouse.png", 512, 288, 96),
    ("bg_lab_raw.jpeg", "bg_lab.png", 512, 288, 96),
    ("bg_tower_raw.jpeg", "bg_tower.png", 512, 288, 96),
    ("bg_fortress_raw.jpeg", "bg_fortress.png", 512, 288, 96),
    ("port_google_raw.jpeg", "port_google.png", 512, 288, 96),
    ("port_apple_raw.jpeg", "port_apple.png", 512, 288, 96),
    ("port_nvidia_raw.jpeg", "port_nvidia.png", 512, 288, 96),
    ("port_gentleman_raw.jpeg", "port_gentleman.png", 512, 288, 96),
    ("boss_mook_raw.jpeg", "boss_mook.png", 512, 288, 96),
    ("boss_sniper_raw.jpeg", "boss_sniper.png", 512, 288, 96),
    ("boss_train_raw.jpeg", "boss_train.png", 512, 288, 96),
    ("boss_mech_raw.jpeg", "boss_mech.png", 512, 288, 96),
    ("boss_reaper_raw.jpeg", "boss_reaper.png", 512, 288, 96),
    ("boss_frost_raw.jpeg", "boss_frost.png", 512, 288, 96),
    ("boss_crusher_raw.jpeg", "boss_crusher.png", 512, 288, 96),
    ("boss_mutant_raw.jpeg", "boss_mutant.png", 512, 288, 96),
    ("boss_warden_raw.jpeg", "boss_warden.png", 512, 288, 96),
    ("boss_kingpin_raw.jpeg", "boss_kingpin.png", 512, 288, 96),
]

def process(src, dst, w, h, colors):
    im = Image.open(src).convert("RGB")
    im = im.resize((w, h), Image.LANCZOS)
    q = im.quantize(colors=colors, method=Image.Quantize.MEDIANCUT, dither=Image.Dither.NONE).convert("RGB")
    q.save(dst, optimize=True)
    print(f"{dst}: {q.size[0]}x{q.size[1]}, {os.path.getsize(dst)//1024} KB")

if __name__ == "__main__":
    import sys
    only = sys.argv[1] if len(sys.argv) > 1 else None
    for raw, out, w, h, c in JOBS:
        if only and only not in out:
            continue
        src = os.path.join(RAW, raw)
        if os.path.exists(src):
            process(src, os.path.join(OUT, out), w, h, c)
        else:
            print("pending", raw)
