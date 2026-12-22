"""Pull the newest Gemini web download into art/raw/<name>_raw.jpeg and run the right processor."""
import glob
import os
import subprocess
import sys
from PIL import Image

name = sys.argv[1]
files = glob.glob("C:/Users/pauli/Downloads/Gemini_Generated_Image_*")
files.sort(key=os.path.getmtime, reverse=True)
src = files[0]
os.makedirs("art/raw", exist_ok=True)
im = Image.open(src).convert("RGB")
raw = f"art/raw/{name}_raw.jpeg"
im.save(raw, quality=95)
print("pulled", os.path.basename(src), im.size, "->", raw)
if name.startswith("spr_"):
    subprocess.run([sys.executable, "scripts/process_sprites.py", name[4:]], check=False)
else:
    subprocess.run([sys.executable, "scripts/process_art.py", name], check=False)
