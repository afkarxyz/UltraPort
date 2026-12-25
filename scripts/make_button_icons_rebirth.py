"""Draws the Xbox button pictures for Rebirth, with the drawing of make_button_icons.py.

make_button_icons_rebirth.py <original.iso> <english.patch or -> <out.bin> [preview.png]   (needs Pillow and numpy)
Most pictures are packed here: "DFS" 1, the full size, the packed size, then LZSS. Unpacked they are a POM header and one packet for
each palette and for the pixels. A picture is 512 wide for a screen of 640, so the round buttons are taller than wide in it."""
import struct
import numpy as np
from make_button_icons import (main, TRIANGLE, CIRCLE, CROSS, SQUARE, L1, R1, L2, R2, COLOR, disc, key)

def unpack(data, size):
    out = bytearray(4078); end = 4078 + size; i = 0
    while len(out) < end:
        flags = data[i]; i += 1
        for bit in range(8):
            if len(out) >= end: break
            if flags >> bit & 1: out.append(data[i]); i += 1
            else:
                place = data[i] | (data[i + 1] & 0xF0) << 4; count = (data[i + 1] & 15) + 3; i += 2
                at = len(out) - ((len(out) - place) & 4095 or 4096)
                for k in range(count): out.append(out[at + k] if at + k >= 0 else 0)
    return bytes(out[4078:end])

class Picture:
    def __init__(s, source, at, palette=0):
        head = source.read(at, 64)
        if head[:4] == b'DFS\1':
            size, packed = struct.unpack('<2I', head[4:12]); b = unpack(source.read(at + 12, packed) + bytes(64), size)
        else: b = source.read(at, 0x60000)
        h = struct.unpack('<16I', b[:64]); assert h[0] == 0x4D4F50, hex(at)
        s.h, s.w, n, more, size = h[1], h[2], h[6] & 0xFFFF, h[6] >> 16, (h[7] & 0xFFFF) * 256
        first, gap = (0xB0, 0x70) if h[3] == 0x10007 else (0xC0, 0x80); step = n * 4 + gap; off = first + (1 + more) * step
        s.four = n == 16; s.raw = b[off:off + size]; p = np.frombuffer(s.raw, np.uint8)
        s.p = (np.stack([p & 15, p >> 4], 1) if s.four else p).reshape(s.h, s.w).copy()
        c = np.frombuffer(b[first + palette * step:][:n * 4], np.uint8).reshape(-1, 4).astype(int)
        if n == 256: j = np.arange(256); c = c[(j & 0xE7) | ((j & 8) << 1) | ((j & 16) >> 1)]
        s.c = c

def D(slot, cx, cy, r, ry, **o): return disc(slot, 0, 0, cx, cy, r, ry=ry, **o)
def text(slot, x, y, w, h, size, **o): return (slot, x, y, w, h, 'text', {'text': size, **o})
def shade(f): return {k: tuple(int(v * f) for v in c) for k, c in COLOR.items()}
SOFT = {'A': (130, 219, 139), 'B': (253, 141, 124), 'X': (152, 152, 228), 'Y': (228, 228, 228)}
def bar(slot, cx, cy, **o): return D(slot, cx, cy, 6.6, 8, **{'fill': (37, 37, 37), 'plain': (112, 112, 112), 'colors': {**shade(.78), 'A': (60, 180, 116)}, **o})
def line(slot, cx, cy, **o): return D(slot, cx, cy, 6.7, 7.9, **{'fill': (32, 26, 52), 'allowed': range(1, 16), 'colors': SOFT, **o})   # in the lines of text, all with one palette
CONFIG, LIT = dict(outline=1, ink=(255, 255, 255), fill=(29, 29, 29)), dict(outline=1, ink=(255, 255, 255), fill=(53, 55, 55), colors={'X': (56, 45, 154)})
DIM = dict(outline=1, ink=(118, 112, 112), fill=(31, 34, 32), colors=shade(.42))
BLUE = dict(fill=(48, 45, 168), colors={**SOFT, 'X': (253, 253, 253), 'Y': (253, 253, 253)}); VIOLET = {**BLUE, 'fill': (34, 4, 90)}
WORD = dict(edge=(40, 32, 66)); GREEN = dict(edge=(28, 112, 72)); NAVY = dict(edge=(44, 42, 160))
SIGNS = [text(CIRCLE, 289, 29, 14, 15, (11, 11), **NAVY), text(SQUARE, 290, 77, 13, 15, (11, 11), **NAVY), text(TRIANGLE, 303, 77, 12, 15, (11, 11), **NAVY), text(CIRCLE, 315, 77, 13, 15, (11, 11), **NAVY)]
TURN = [D(CIRCLE, 228, 220, 6.6, 7.6, fill=(10, 8, 16), colors=shade(.42)), D(CIRCLE, 228, 244, 6.6, 7.6, fill=(33, 26, 53), colors={'B': (233, 60, 34)}),
        key(R1, 14, 121, 37, 22, (4, 3, 33, 19), (24, 14), fill='rows', ink=(232, 232, 232))]
PICTURES = [
    (0x5FA9C0, [bar(CIRCLE, 116, 140), bar(CROSS, 171, 140)] + [D(s, x, 184, 11.5, 13.4, **CONFIG) for s, x in ((TRIANGLE, 56), (CIRCLE, 96), (SQUARE, 136), (CROSS, 176))], {}),
    (0x166C1C0, [bar(CIRCLE, 116, 140), bar(CROSS, 171, 140)], {}),
    (0x1EB4A00, [bar(CIRCLE, 262.5, 492), bar(CROSS, 317.5, 492), bar(TRIANGLE, 399.5, 492), bar(TRIANGLE, 399.5, 412, fill=(24, 24, 24), colors={k: (64, 64, 64) for k in COLOR})], {}),
    (0x1E2C000, [bar(CIRCLE, 76.5, 188)], {}),
    (0x1C6C440, [D(s, x, y + dy, 8.8, 10.4, **o) for dy, o in ((0, LIT), (64, DIM)) for s, x, y in ((CROSS, 156, 20), (TRIANGLE, 180, 20), (CIRCLE, 156, 52), (SQUARE, 180, 52))], {}),
    (0x1C783C0, TURN + [text(L1, 3, 235, 19, 16, (15, 12), **GREEN), text(R1, 35, 235, 21, 16, (17, 12), **GREEN)], dict(only='en')),
    (0x1C783C0, TURN + [text(L1, 4, 236, 20, 17, (15, 11), **GREEN), text(R1, 37, 236, 21, 17, (16, 11), **GREEN)], dict(only='ja')),
    (0x1D20800, [line(CROSS, 10, 212, allowed=range(1, 10), plain=(152, 152, 228), colors={k: (152, 152, 228) for k in COLOR})], dict(palette=19)),
    (0x1CDA000, SIGNS, {}),
    (0x1E45000, [line(CIRCLE, 41, 164, **BLUE)], dict(only='ja')), (0x1E45000, [line(CIRCLE, 40, 171, **BLUE)], dict(only='en')),
    (0x1E55800, [line(s, x, 140, **BLUE) for s, x in ((SQUARE, 42), (TRIANGLE, 72), (CIRCLE, 100))], dict(only='ja')),
    (0x1E55800, [line(s, x, 147, **BLUE) for s, x in ((SQUARE, 40), (TRIANGLE, 67), (CIRCLE, 92))], dict(only='en')),
    (0x1E76800, [line(s, x, 204, **VIOLET) for s, x in ((SQUARE, 42), (TRIANGLE, 72), (CIRCLE, 100))], dict(only='ja')),
    (0x1E76800, [line(s, x, 204, **BLUE) for s, x in ((SQUARE, 40), (TRIANGLE, 67), (CIRCLE, 92))], dict(only='en')),
]
# The lines of the Tutorial: the buttons are found where the cells below appear again. Japanese has its own R1 and R2.
BUTTONS = [(0x1D53000, line(SQUARE, 19, 59)), (0x1D53000, line(CIRCLE, 19, 203)), (0x1D74000, line(CROSS, 70, 35)), (0x1DB6000, line(CROSS, 19, 179)), (0x1DB6000, line(TRIANGLE, 201, 107))]
WORDS = [(0x1D84800, text(R1, 52, 28, 21, 15, (18, 12), **WORD)), (0x1D84800, text(R2, 61, 172, 21, 15, (18, 12), **WORD)),
         (0x1D84800, text(R1, 9, 27, 24, 16, (19, 12), **WORD), 'ja'), (0x1D84800, text(R2, 9, 171, 24, 16, (19, 12), **WORD), 'ja'),
         (0x1DB6000, text(R1, 74, 99, 24, 16, (19, 12), **WORD), 'ja'), (0x1D29800, text(R1, 10, 123, 23, 16, (19, 12), **WORD), 'ja')]
GROUPS = [([0x1D29800, 0x1D42800, 0x1D53000, 0x1D63800, 0x1D74000, 0x1D84800, 0x1D95000, 0x1DA5800, 0x1DB6000], BUTTONS + WORDS)]
if __name__ == '__main__': main(PICTURES, GROUPS, Picture)
