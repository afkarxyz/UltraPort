"""Draws the Xbox button pictures for UFE3 (--button-pictures; format: button_pictures.cpp).

make_button_icons.py <original.iso> <english.patch or -> <out.bin> [preview.png]   (needs Pillow and numpy)
The game's pictures lie on the disc as they are sent to the GS: a header (POM), palettes, then palette numbers. The button cells
are found in the Japanese and the English pictures, and for each cell a picture is drawn here for every button of an Xbox pad.
The file holds those drawings and a check value of the picture they go into, no picture of the game."""
import struct, sys
from bisect import bisect_right
from pathlib import Path
import numpy as np
from PIL import Image, ImageDraw, ImageFont
S = 2048
FONT = Path(__file__).resolve().parent.parent / 'launcher/src/bin/ultraport/astryx/assets/themes/fonts/poppins/Poppins-Bold.ttf'
TRIANGLE, CIRCLE, CROSS, SQUARE, L1, R1, L2, R2 = range(8)
LABELS = ['A', 'B', 'X', 'Y', 'LB', 'RB', 'LT', 'RT', 'LS', 'RS']
DEFAULT = {TRIANGLE: 3, CIRCLE: 1, CROSS: 0, SQUARE: 2, L1: 4, R1: 5, L2: 6, R2: 7}
COLOR = {'A': (112, 216, 96), 'B': (244, 88, 78), 'X': (92, 150, 246), 'Y': (250, 204, 60)}
WHITE, DARK = (236, 236, 236), (30, 30, 34)

class Disc:
    def __init__(s, iso, patch=None):
        s.f = open(iso, 'rb'); s.runs = []
        if patch:
            s.p = open(patch, 'rb'); h = s.p.read(16); assert h[:8] == b'DISCPAT1'
            g, r = struct.unpack('<2I', h[8:]); s.p.read(24 * g); b = s.p.read(12 * r)
            s.runs = [struct.unpack_from('<3I', b, 12 * i) for i in range(r)]; n = 16 + 24 * g + 12 * r; s.data = n + (-n % S)
            s.starts = [x[0] for x in s.runs]
    def read(s, at, n):
        s.f.seek(at); b = np.frombuffer(s.f.read(n), np.uint8).copy()
        i = max(0, bisect_right(s.starts, at // S) - 1) if s.runs else 0
        while i < len(s.runs) and s.runs[i][0] * S < at + n:
            q, c, d = s.runs[i]; lo, hi = max(at, q * S), min(at + n, (q + c) * S); i += 1
            if hi > lo:
                s.p.seek(s.data + d * S + lo - q * S); b[lo - at:hi - at] ^= np.frombuffer(s.p.read(hi - lo), np.uint8)
        return b.tobytes()

class Picture:
    def __init__(s, disc, at, pixels=None, colors=None, palette=0):
        h = struct.unpack('<16I', disc.read(at, 64)); assert h[0] == 0x4D4F50, hex(at)
        s.h, s.w, n, more, size = h[1], h[2], h[6] & 0xFFFF, h[6] >> 16, (h[7] & 0xFFFF) * 256
        off = pixels or 0x40 + (1 + more) * n * 4; b = disc.read(at, off + size); s.four = n == 16; s.raw = b[off:]
        p = np.frombuffer(s.raw, np.uint8); s.p = (np.stack([p & 15, p >> 4], 1) if s.four else p).reshape(s.h, s.w).copy()
        c = np.frombuffer(b[(colors or 0x40) + palette * n * 4:][:n * 4], np.uint8).reshape(-1, 4).astype(int)
        if n == 256: j = np.arange(256); c = c[(j & 0xE7) | ((j & 8) << 1) | ((j & 16) >> 1)]
        s.c = c

def check(raw):
    h = 0xCBF29CE484222325
    for w in struct.unpack(f'<{len(raw) // 8}Q', raw):
        h = (h ^ w) * 0x100000001B3 & 0xFFFFFFFFFFFFFFFF; h ^= h >> 32
    return h

Z = 16
def text_mask(label, w, h, cx, cy, tw, th):
    """The label as coverage on a w x h cell, its letters tw x th pixels around (cx, cy)."""
    f = ImageFont.truetype(str(FONT), 400); l, t, r, b = f.getbbox(label); m = Image.new('L', (r - l, b - t)); ImageDraw.Draw(m).text((-l, -t), label, font=f, fill=255)
    m = m.resize((max(1, round(tw * Z)), max(1, round(th * Z))), Image.LANCZOS); big = Image.new('L', (w * Z, h * Z)); big.paste(m, (round((cx - tw / 2) * Z), round((cy - th / 2) * Z)))
    return big
def cover(big, w, h): return np.asarray(big.resize((w, h), Image.BOX)).astype(float) / 255
def grow(big, px):
    a = np.asarray(big) > 127; o = a.copy(); n = round(px * Z)
    for dy in range(-n, n + 1, 2):
        for dx in range(-n, n + 1, 2):
            if dx * dx + dy * dy <= n * n: o |= np.roll(a, (dy, dx), (0, 1))
    return Image.fromarray((o * 255).astype(np.uint8))

def draw(pic, cell, label):
    """The palette numbers of a cell with a label in place of its button. cell: x, y, w, h, kind and what the kind needs."""
    x, y, w, h, kind, o = cell[1:7]; old = pic.p[y:y + h, x:x + w]; face = len(label) == 1; col = np.array({**COLOR, **o.get('colors', {})}.get(label, WHITE), float)
    allowed = o.get('allowed'); al = pic.c[:, 3] >= 0x60; ok = np.zeros(len(pic.c), bool); ok[np.unique(allowed if allowed is not None else pic.p)] = True; ok &= al
    ids = np.flatnonzero(ok); rgb = pic.c[ids, :3].astype(float); base = pic.c[old, :3].astype(float)
    near = lambda c: rgb[np.argmin(((rgb - c) ** 2).sum(1))]
    # A colour the palette does not have: white rather than another button's colour.
    if face and ((near(col) - col) ** 2).sum() > 70 ** 2: col = np.array(o.get('plain', WHITE), float)
    if kind == 'disc':
        cx, cy, r = o['cx'], o['cy'], o['r']; ry = o.get('ry', r); m = Image.new('L', (w * Z, h * Z)); ImageDraw.Draw(m).ellipse([(cx - r) * Z, (cy - ry) * Z, (cx + r) * Z, (cy + ry) * Z], fill=255); inside = cover(m, w, h)
        th = ry * (1.16 if face else .8); tw = {'A': 1.0, 'B': .84, 'X': 1.0, 'Y': 1.0}.get(label, 1.75) * th * (1 if face else 1.05) * r / ry
        tm = text_mask(label, w, h, cx, cy, tw, th); fill = np.broadcast_to(np.array(o.get('fill', DARK), float), base.shape)
        out = fill
        if 'ring' in o:  # a button drawn whole, its rim in the colour of the letter: from this part of the radius outwards
            q = Image.new('L', (w * Z, h * Z)); ImageDraw.Draw(q).ellipse([(cx - r * o['ring']) * Z, (cy - ry * o['ring']) * Z, (cx + r * o['ring']) * Z, (cy + ry * o['ring']) * Z], fill=255)
            q = cover(q, w, h)[..., None]; out = fill * q + col * (1 - q)
        if o.get('outline'):  # the big buttons of the fight and Key Config: a light or dark letter with a coloured rim
            rim = cover(grow(tm, 1.1), w, h)[..., None]; out = out * (1 - rim) + col * rim; ink = np.array(o['ink'], float)
        else: ink = col
        t = cover(tm, w, h)[..., None]; out = out * (1 - t) + ink * t; mask = inside
    elif kind == 'key':
        x0, y0, x1, y1 = o['in']; m = Image.new('L', (w * Z, h * Z)); ImageDraw.Draw(m).rectangle([x0 * Z, y0 * Z, x1 * Z - 1, y1 * Z - 1], fill=255); mask = cover(m, w, h)
        tw, th = o['text']; tw = tw if not face else tw * .5; tm = text_mask(label, w, h, (x0 + x1) / 2 + o.get('dx', 0), (y0 + y1) / 2 + o.get('dy', 0), tw, th)
        fill = o.get('fill', DARK); fill = pic.c[np.bincount(old.reshape(-1)).argmax(), :3] if fill is None else fill
        fill = base[:, 1:4].mean(1)[:, None] if isinstance(fill, str) else np.array(fill, float); t = cover(tm, w, h)[..., None]; out = fill * (1 - t) + np.array(o.get('ink', WHITE), float) * t
    elif kind == 'text':  # a word in a line of text: white with the soft rim of the letters next to it
        tw, th = o['text']; tw = tw * .5 if face else tw; tm = text_mask(label, w, h, w / 2 + o.get('dx', 0), h / 2 + o.get('dy', 0), tw, th); rim = cover(grow(tm, o.get('rim', 1)), w, h); t = cover(tm, w, h)
        rgba = pic.c.astype(float); rgba[:, 3] = np.minimum(rgba[:, 3] / 128, 1); rgba[:, :3] *= rgba[:, 3:]; used = np.unique(old)
        a = np.maximum(rim, t)[..., None]; want = np.concatenate([(np.array(o['edge'], float) * (1 - t[..., None]) + np.array(o.get('ink', WHITE), float) * t[..., None]) * a, a], 2); scale = np.array([1, 1, 1, 255.])
        return used[np.argmin((((want[:, :, None] - rgba[used][None, None]) * scale) ** 2).sum(3), 2)].astype(old.dtype)
    else:  # 'bare': a small glyph with a black rim on nothing
        tw, th = o['text']; tw = tw if not face else min(tw, th * .95); tm = text_mask(label, w, h, w / 2 + o.get('dx', 0), h / 2 + o.get('dy', 0), tw, th); rim = cover(grow(tm, 1.0), w, h); t = cover(tm, w, h)[..., None]
        out = np.zeros(base.shape) * (1 - t) + col * t; mask = rim
    new = old.copy() if kind != 'bare' else np.full_like(old, np.bincount(pic.p.reshape(-1)).argmax())
    if kind == 'disc':  # soft edge against the game's own rim
        out = base * (1 - mask[..., None]) + out * mask[..., None]; put = mask > .02
    else: put = mask > .4
    best = ids[np.argmin(((out[:, :, None, :] - rgb[None, None]) ** 2).sum(3), 2)]
    new[put] = best[put]; return new

def disc(slot, x, y, cx, cy, r, n=None, **o):
    n = n or int(max(r, o.get('ry', r)) * 2 + 4); x0, y0 = int(cx - n / 2), int(cy - n / 2)
    return (slot, x0, y0, n, n, 'disc', dict(cx=cx - x0, cy=cy - y0, r=r, **o))
def key(slot, x, y, w, h, inside, text, **o): return (slot, x, y, w, h, 'key', {'in': inside, 'text': text, **o})
def bare(slot, x, y, w, h, text, **o): return (slot, x, y, w, h, 'bare', {'text': text, **o})
def D(slot, cx, cy, r, **o): return disc(slot, 0, 0, cx, cy, r, **o)

def own(slot, x, y, w, h, text, **o): return key(slot, x, y, w, h, (0, 0, w, h), text, fill=None, **o)
LIT, DIM = dict(outline=1, ink=(255, 255, 255), fill=(74, 74, 74)), dict(outline=1, ink=(24, 20, 30), fill=(74, 74, 74))
FACES = (TRIANGLE, CIRCLE, CROSS, SQUARE)
SMALL = [bare(TRIANGLE, 34, 32, 14, 14, (12, 12)), bare(SQUARE, 48, 32, 14, 14, (12, 12)), bare(CIRCLE, 62, 32, 13, 14, (11, 12)), bare(CROSS, 75, 32, 13, 14, (11, 12)),
         bare(R1, 88, 32, 14, 11, (12, 9)), bare(R2, 103, 32, 16, 11, (13, 9)), bare(L1, 122, 32, 14, 11, (12, 9)), bare(L2, 138, 32, 15, 11, (12, 9)),
         bare(CIRCLE, 48, 46, 14, 14, (12, 12)), bare(CROSS, 62, 46, 14, 14, (12, 12)), bare(R1, 76, 46, 14, 14, (12, 12)), bare(R2, 90, 46, 14, 14, (12, 12)),
         bare(L1, 104, 46, 14, 14, (12, 12)), bare(L2, 118, 46, 14, 14, (12, 12))]
TUTORIAL = [(0x14B95000, D(SQUARE, 20.5, 51.5, 8.4)), (0x14B95000, D(TRIANGLE, 80.5, 51.5, 8.4)), (0x14BF6000, D(CROSS, 137.5, 148, 8.4)), (0x14BF6000, D(CIRCLE, 164.5, 148, 8.4)),
            (0x14B95000, D(CROSS, 254.5, 211.5, 8.4))] + \
           [(0x14C3F000, key(s, x, 49, 21, 22, (1, 1, 20, 21), (15, 13))) for s, x in ((R1, 2), (R2, 26), (L1, 50), (L2, 75))]
# Pictures: place on the disc, cells, and where needed the place of the palette numbers, the palette. The cells of a list of
# (picture, cell) are looked for in all the pictures given with it (the texts differ in the two languages, the buttons do not).
PICTURES = [
    (0x13CE1000, [D(CIRCLE, 24, 18, 7.4)], {}),
    (0x15195000, SMALL, {}),
    (0x16CF82C0, [D(s, 11, 10.5 + 22 * i, 8.7) for i, s in enumerate((TRIANGLE, SQUARE, CIRCLE, CROSS))] + [key(s, 65, 22 * i, 26, 19, (3, 3, 23, 16), (15, 10)) for i, s in enumerate((R1, R2, L1, L2))], {}),
    (0x16500800, [D(CIRCLE, 114, 84, 6), D(CROSS, 155, 84, 6)], {}),
    (0x14A4D800, [D(s, 24 + 40 * i, 151, 13.3, **LIT) for i, s in enumerate((TRIANGLE, CIRCLE, CROSS, SQUARE))] + [own(s, 14 + 48 * i, 184, 28, 16, (23, 13)) for i, s in enumerate((L1, L2, R1, R2))], {}),
    (0x14C61800, [D(CIRCLE, 101, 58.5, 7.6), D(CROSS, 101, 86.4, 7.2)], {}),
    (0x14C72000, [D(CIRCLE, 31, 30, 7.4), D(TRIANGLE, 201, 30, 7.4), D(SQUARE, 315, 30, 7.4), D(CROSS, 417, 30, 7.4)], {}),
    (0x14C51000, [key(L1, 16, 105, 19, 15, (1, 1, 18, 14), (14, 10)), key(L2, 16, 132, 19, 15, (1, 1, 18, 14), (14, 10)), key(R1, 16, 159, 19, 15, (1, 1, 18, 14), (14, 10))], {}),
    (0x16F1E000, [D(CIRCLE, 12, 10, 6.6)], dict(palette=1)),
    (0x16EDD000, [D(s, x, y, 10.2, **o) for o, y0 in ((LIT, 124), (DIM, 180)) for s, x, y in ((TRIANGLE, 156, y0), (CIRCLE, 188, y0), (CROSS, 156, y0 + 28), (SQUARE, 188, y0 + 28))] + [own(R1, 214, 120, 28, 16, (23, 13))], dict(pixels=0xE40, colors=0xC0)),
    (0x16EEE000, [own(R1, 215, y, 26, 15, (20, 12), ink=(232, 232, 232)) for y in (105, 196, 230)], dict(pixels=0xD80, colors=0x240)),
]
GROUPS = [([0x1662B800, 0x14B41800], [(0x1662B800, D(CIRCLE, 85, 10, 6.8)), (0x1662B800, D(CROSS, 154, 10, 6.8))]),
          ([0x14B6C800, 0x14B95000, 0x14BC5800, 0x14BF6000, 0x14C1E800, 0x14C3F000, 0x14C47800], TUTORIAL)]

def places(source, cell, pic):
    """Where the cell's button is in another picture: the same palette numbers but for a few."""
    slot, x, y, w, h, kind, o = cell; a = source.p[y:y + h, x:x + w].astype(int)
    if kind == 'disc': yy, xx = np.mgrid[:h, :w]; use = (xx + .5 - o['cx']) ** 2 / o['r'] ** 2 + (yy + .5 - o['cy']) ** 2 / o.get('ry', o['r']) ** 2 < 1
    else: use = np.ones((h, w), bool); use[:2] = use[-2:] = False; use[:, :2] = use[:, -2:] = False
    miss = np.zeros((pic.h - h + 1, pic.w - w + 1), int); p = pic.p
    for yy, xx in zip(*np.nonzero(use)): miss += p[yy:yy + pic.h - h + 1, xx:xx + pic.w - w + 1] != a[yy, xx]
    limit = use.sum() * (.3 if kind == 'disc' else .12)
    return [(int(miss[Y, X]) / use.sum(), int(X), int(Y)) for Y, X in zip(*np.nonzero(miss <= limit))]

def main(pictures=PICTURES, groups=GROUPS, Picture=Picture):
    iso, patch, out = sys.argv[1:4]; discs = [('ja', Disc(iso))] + ([('en', Disc(iso, patch))] if patch != '-' else [])
    done, sheet = {}, []
    def add(name, at, pic, cells):
        k = (len(pic.raw), check(pic.raw))
        if k in done or not cells: return
        body = b''; shown = pic.p.copy()
        for cell in cells:
            slot, x, y, w, h = cell[:5]; body += struct.pack('<2I', slot, 0)[:4]
            for n, label in enumerate(LABELS):
                q = pic.p.copy(); q[y:y + h, x:x + w] = draw(pic, cell, label)
                if n == DEFAULT[slot]: shown[y:y + h, x:x + w] = q[y:y + h, x:x + w]
                b = q.reshape(-1); b = (b[::2] | b[1::2] << 4).astype(np.uint8) if pic.four else b
                d = np.flatnonzero(b != np.frombuffer(pic.raw, np.uint8)); runs = np.split(d, np.flatnonzero(np.diff(d) != 1) + 1) if len(d) else []
                body += struct.pack('<I', len(runs)) + b''.join(struct.pack('<2I', r[0], len(r)) + b[r].tobytes() for r in runs)
        done[k] = struct.pack('<IIQ', k[0], len(cells), k[1]) + body; sheet.append((name, at, pic, shown, cells))
    for name, disc_ in discs:
        for at, cells, o in pictures:
            if o.get('only', name) == name: add(name, at, Picture(disc_, at, **{k: v for k, v in o.items() if k != 'only'}), cells)
        for ats, cells in groups:
            P = {at: Picture(disc_, at) for at in ats}; ref = {(at, *l): Picture(dict(discs)[l[0]] if l else discs[-1][1], at) for at, _, *l in cells}  # a cell may name its language
            for at in ats:
                found = []
                # A small shift or the wrong button matches a little too: the best first, one button a place.
                for _, X, Y, cell in sorted(((m, X, Y, c) for src, c, *l in cells for m, X, Y in places(ref[(src, *l)], c, P[at])), key=lambda f: f[:3]):
                    if all(abs(X - f[1]) > 6 or abs(Y - f[2]) > 6 for f in found): found.append((cell[0], X, Y) + cell[3:])
                print(name, hex(at), [(f[0], f[1], f[2]) for f in found]); add(name, at, P[at], found)
    Path(out).parent.mkdir(parents=True, exist_ok=True)
    Path(out).write_bytes(b'BTNPICT1' + struct.pack('<2I', len(done), len(LABELS)) + b''.join(done.values())); print(len(done), 'pictures,', Path(out).stat().st_size, 'bytes')
    if len(sys.argv) > 4:
        rows = []; z = 5
        for name, at, pic, shown, cells in sheet:
            tiles = []
            for c in cells[:16]:
                x, y, w, h = c[1:5]; box = (slice(max(0, y - 3), y + h + 3), slice(max(0, x - 3), x + w + 3))
                for p in (pic.p, shown):
                    v = pic.c[p[box]]; al = np.minimum(v[..., 3:] * 2, 255); tiles.append(Image.fromarray(((v[..., :3] * al + np.array([40, 60, 110]) * (255 - al)) // 255).astype(np.uint8)).resize((v.shape[1] * z, v.shape[0] * z), 0))
            rows.append((f'{name} {at:x}', tiles))
        W = 2000; im = Image.new('RGB', (W, 8000)); d = ImageDraw.Draw(im); x = y = rh = 0
        for t, tiles in rows:
            for i, tile in enumerate(tiles):
                if x + tile.width > W: x = 0; y += rh + 13; rh = 0
                im.paste(tile, (x, y + 11)); rh = max(rh, tile.height)
                if i == 0: d.text((x, y), t, fill=(255, 255, 0))
                x += tile.width + (1 if i % 2 == 0 else 8)
        im.crop((0, 0, W, y + rh + 13)).save(sys.argv[4])
if __name__ == '__main__': main()
