#!/usr/bin/env bash
# Copies the newest Gemini-generated image from Downloads into art/raw/<name>_raw.jpeg and processes it.
set -euo pipefail
name="$1"
src=$(ls -t "C:/Users/pauli/Downloads"/Gemini_Generated_Image_*.jpeg 2>/dev/null | head -1)
if [ -z "$src" ]; then echo "no download found"; exit 1; fi
cp "$src" "art/raw/${name}_raw.jpeg"
echo "taken $src -> art/raw/${name}_raw.jpeg"
python scripts/process_art.py "$name"
python - "$name" <<'PY'
import sys
from PIL import Image
n = sys.argv[1]
im = Image.open(f'art/{n}.png')
im.resize((1024, 576), Image.NEAREST).save(f'art/raw/{n}_check.png')
PY
