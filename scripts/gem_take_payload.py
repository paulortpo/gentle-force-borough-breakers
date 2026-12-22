"""Decode media/captures/gem_payload.b64 (downscaled JPEG from the Gemini tab) into art/raw/<name>_raw.jpeg."""
import base64
import io
import os
import subprocess
import sys
from PIL import Image

name = sys.argv[1]
with open("media/captures/gem_payload.b64", "r", encoding="ascii") as f:
    raw = base64.b64decode(f.read())
im = Image.open(io.BytesIO(raw)).convert("RGB")
os.makedirs("art/raw", exist_ok=True)
dst = f"art/raw/{name}_raw.jpeg"
im.save(dst, quality=95)
print("payload", im.size, "->", dst)
if name.startswith("story_"):
    subprocess.run([sys.executable, "scripts/process_art.py", name], check=False)
    Image.open(f"art/{name}.png").resize((1024, 576), Image.NEAREST).save(f"art/raw/{name}_check.png")
