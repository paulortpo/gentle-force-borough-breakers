"""Cut a chroma-background sprite SHEET (rows x cols grid) into individual sprites.
Usage: cut_sheet.py <raw_name> <rows> <cols> <out_prefix> <target_h> [colors] [names...]
Outputs art/<out_prefix>_<i>.png (i = row*cols+col), or art/<name>.png when names are given.
"""
import os
import sys
from collections import Counter, deque
from PIL import Image

RAW = "art/raw"
OUT = "art"


def key_mask(im):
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
    return vis


def cut_cell(im, vis, x0, y0, x1, y1, target_h, colors):
    px = im.load()
    minx, miny, maxx, maxy = x1, y1, x0, y0
    for y in range(y0, y1):
        for x in range(x0, x1):
            if not vis[y][x]:
                c = px[x, y]
                if c[1] > 120 and c[1] - max(c[0], c[2]) > 45:
                    continue
                minx = min(minx, x)
                maxx = max(maxx, x)
                miny = min(miny, y)
                maxy = max(maxy, y)
    if maxx <= minx:
        return None
    pad = 3
    minx = max(x0, minx - pad)
    miny = max(y0, miny - pad)
    maxx = min(x1, maxx + pad + 1)
    maxy = min(y1, maxy + pad + 1)
    cw, ch = maxx - minx, maxy - miny
    rgba = Image.new("RGBA", (cw, ch))
    rp = rgba.load()
    for y in range(ch):
        for x in range(cw):
            ox, oy = minx + x, miny + y
            c = px[ox, oy]
            if vis[oy][ox] or (c[1] > 120 and c[1] - max(c[0], c[2]) > 45):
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
    return out


if __name__ == "__main__":
    raw_name, rows, cols, prefix, target_h = sys.argv[1], int(sys.argv[2]), int(sys.argv[3]), sys.argv[4], int(sys.argv[5])
    colors = int(sys.argv[6]) if len(sys.argv) > 6 else 64
    names = sys.argv[7:]
    im = Image.open(os.path.join(RAW, f"{raw_name}_raw.jpeg")).convert("RGB")
    vis = key_mask(im)
    w, h = im.size
    cw, ch = w // cols, h // rows
    outs = []
    for r in range(rows):
        for c in range(cols):
            i = r * cols + c
            cell = cut_cell(im, vis, c * cw, r * ch, (c + 1) * cw, (r + 1) * ch, target_h, colors)
            if cell is None:
                print("empty cell", i)
                continue
            name = names[i] if i < len(names) else f"{prefix}_{i}"
            dst = os.path.join(OUT, f"{name}.png")
            cell.save(dst, optimize=True)
            outs.append(cell)
            print(dst, cell.size)
    # contact sheet preview
    if outs:
        pw = sum(o.width for o in outs) + 8 * (len(outs) + 1)
        ph = max(o.height for o in outs) + 16
        prev = Image.new("RGB", (pw, ph), (40, 40, 60))
        x = 8
        for o in outs:
            prev.paste(o, (x, ph - 8 - o.height), o)
            x += o.width + 8
        prev.save(os.path.join(RAW, f"{prefix}_sheet_check.png"))
