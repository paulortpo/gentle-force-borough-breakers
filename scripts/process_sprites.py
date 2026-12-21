"""Turn AI-generated chroma-background sprite art into small RGBA pixel-art sprites for in-game use."""
import os
import sys
from collections import deque
from PIL import Image

RAW = "art/raw"
OUT = "art"

def process(name, target_h=44, colors=64):
    src = os.path.join(RAW, f"spr_{name}_raw.jpeg")
    if not os.path.exists(src):
        print("pending", src); return
    im = Image.open(src).convert("RGB")
    w, h = im.size
    px = im.load()
    # sample border colours to detect the chroma key colour
    border = [px[x, 2] for x in range(0, w, max(1, w // 40))] + [px[2, y] for y in range(0, h, max(1, h // 40))]
    # key = most common quantised border colour
    from collections import Counter
    key = Counter((c[0] // 24, c[1] // 24, c[2] // 24) for c in border).most_common(1)[0][0]
    kc = (key[0] * 24 + 12, key[1] * 24 + 12, key[2] * 24 + 12)
    def is_key(c):
        return abs(c[0] - kc[0]) + abs(c[1] - kc[1]) + abs(c[2] - kc[2]) < 90
    # flood fill key colour from the border (keeps green details inside the character)
    vis = [[False] * w for _ in range(h)]
    dq = deque()
    for x in range(w):
        for y in (0, h - 1):
            if is_key(px[x, y]) and not vis[y][x]:
                vis[y][x] = True; dq.append((x, y))
    for y in range(h):
        for x in (0, w - 1):
            if is_key(px[x, y]) and not vis[y][x]:
                vis[y][x] = True; dq.append((x, y))
    while dq:
        x, y = dq.popleft()
        for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
            nx, ny = x + dx, y + dy
            if 0 <= nx < w and 0 <= ny < h and not vis[ny][nx] and is_key(px[nx, ny]):
                vis[ny][nx] = True; dq.append((nx, ny))
    minx, miny, maxx, maxy = w, h, 0, 0
    for y in range(h):
        for x in range(w):
            if not vis[y][x]:
                minx = min(minx, x); maxx = max(maxx, x); miny = min(miny, y); maxy = max(maxy, y)
    if maxx <= minx:
        print("no foreground found for", name); return
    pad = 4
    minx = max(0, minx - pad); miny = max(0, miny - pad); maxx = min(w, maxx + pad + 1); maxy = min(h, maxy + pad + 1)
    cw, ch = maxx - minx, maxy - miny
    rgba = Image.new("RGBA", (cw, ch))
    rp = rgba.load()
    for y in range(ch):
        for x in range(cw):
            ox, oy = minx + x, miny + y
            if vis[oy][ox]:
                rp[x, y] = (0, 0, 0, 0)
            else:
                rp[x, y] = px[ox, oy] + (255,)
    scale = target_h / ch
    nw, nh = max(1, int(cw * scale)), target_h
    small = rgba.resize((nw, nh), Image.LANCZOS)
    # clean semi-transparent noise, quantise colours
    sp = small.load()
    for y in range(nh):
        for x in range(nw):
            r, g, b, a = sp[x, y]
            sp[x, y] = (r, g, b, 255 if a >= 110 else 0)
    rgb = Image.new("RGB", (nw, nh), (0, 0, 0))
    qp = rgb.load()
    for y in range(nh):
        for x in range(nw):
            qp[x, y] = sp[x, y][:3]
    q = rgb.quantize(colors=colors, method=Image.Quantize.MEDIANCUT, dither=Image.Dither.NONE).convert("RGB")
    qpx = q.load()
    out = Image.new("RGBA", (nw, nh))
    op = out.load()
    for y in range(nh):
        for x in range(nw):
            op[x, y] = qpx[x, y] + (sp[x, y][3],)
    dst = os.path.join(OUT, f"spr_{name}.png")
    out.save(dst, optimize=True)
    # preview on dark checker
    prev = Image.new("RGB", (nw * 6, nh * 6), (40, 40, 60))
    prev.paste(out.resize((nw * 6, nh * 6), Image.NEAREST), (0, 0), out.resize((nw * 6, nh * 6), Image.NEAREST))
    prev.save(os.path.join(RAW, f"spr_{name}_check.png"))
    print(f"{dst}: {nw}x{nh}, {os.path.getsize(dst)//1024} KB")

if __name__ == "__main__":
    names = sys.argv[1:] if len(sys.argv) > 1 else ["google", "apple", "nvidia"]
    for n in names:
        process(n)
