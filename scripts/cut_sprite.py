"""Cut a chroma-background AI sprite (art/raw/<raw>_raw.jpeg) into art/<out>.png at target_h pixels tall."""
import os
import sys
from collections import Counter, deque
from PIL import Image

RAW = "art/raw"
OUT = "art"


def cut(raw_name, out_name, target_h, colors=64):
    src = os.path.join(RAW, f"{raw_name}_raw.jpeg")
    im = Image.open(src).convert("RGB")
    w, h = im.size
    px = im.load()
    border = [px[x, 2] for x in range(0, w, max(1, w // 40))] + [px[2, y] for y in range(0, h, max(1, h // 40))]
    key = Counter((c[0] // 24, c[1] // 24, c[2] // 24) for c in border).most_common(1)[0][0]
    kc = (key[0] * 24 + 12, key[1] * 24 + 12, key[2] * 24 + 12)

    def is_key(c):
        return abs(c[0] - kc[0]) + abs(c[1] - kc[1]) + abs(c[2] - kc[2]) < 100

    vis = [[False] * w for _ in range(h)]
    dq = deque()
    for x in range(w):
        for y in (0, h - 1):
            if is_key(px[x, y]) and not vis[y][x]:
                vis[y][x] = True
                dq.append((x, y))
    for y in range(h):
        for x in (0, w - 1):
            if is_key(px[x, y]) and not vis[y][x]:
                vis[y][x] = True
                dq.append((x, y))
    while dq:
        x, y = dq.popleft()
        for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
            nx, ny = x + dx, y + dy
            if 0 <= nx < w and 0 <= ny < h and not vis[ny][nx] and is_key(px[nx, ny]):
                vis[ny][nx] = True
                dq.append((nx, ny))
    minx, miny, maxx, maxy = w, h, 0, 0
    for y in range(h):
        for x in range(w):
            if not vis[y][x]:
                minx = min(minx, x)
                maxx = max(maxx, x)
                miny = min(miny, y)
                maxy = max(maxy, y)
    if maxx <= minx:
        print("no foreground found for", raw_name)
        return
    pad = 4
    minx = max(0, minx - pad)
    miny = max(0, miny - pad)
    maxx = min(w, maxx + pad + 1)
    maxy = min(h, maxy + pad + 1)
    cw, ch = maxx - minx, maxy - miny
    rgba = Image.new("RGBA", (cw, ch))
    rp = rgba.load()
    for y in range(ch):
        for x in range(cw):
            ox, oy = minx + x, miny + y
            c = px[ox, oy]
            green_residue = c[1] > 120 and c[1] - max(c[0], c[2]) > 45
            if vis[oy][ox] or green_residue:
                rp[x, y] = (0, 0, 0, 0)
            else:
                rp[x, y] = c + (255,)
    scale = target_h / ch
    nw, nh = max(1, int(cw * scale)), target_h
    small = rgba.resize((nw, nh), Image.LANCZOS)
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
    dst = os.path.join(OUT, f"{out_name}.png")
    out.save(dst, optimize=True)
    prev = Image.new("RGB", (nw * 4, nh * 4), (40, 40, 60))
    big = out.resize((nw * 4, nh * 4), Image.NEAREST)
    prev.paste(big, (0, 0), big)
    prev.save(os.path.join(RAW, f"{out_name}_check.png"))
    print(f"{dst}: {nw}x{nh}, {os.path.getsize(dst)//1024} KB")


if __name__ == "__main__":
    raw_name, out_name, target_h = sys.argv[1], sys.argv[2], int(sys.argv[3])
    colors = int(sys.argv[4]) if len(sys.argv) > 4 else 64
    cut(raw_name, out_name, target_h, colors)
