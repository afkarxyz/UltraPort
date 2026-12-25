"""Draws the Xbox button pictures for UFE2, with the drawing of make_button_icons.py.

make_button_icons_ufe2.py <original.iso> <english.patch or -> <out.bin> [preview.png]   (needs Pillow and numpy)
Pictures lie on the disc as in UFE3, some packed as in Rebirth. In the lines of How to Play the buttons are elsewhere in each language."""
import struct
import make_button_icons as icons
from make_button_icons import main, TRIANGLE, CIRCLE, CROSS, SQUARE, L1, R1, L2, R2, LIT, D, key
from make_button_icons_rebirth import unpack

class Unpacked:
    def __init__(s, b): s.b = b
    def read(s, at, n): return s.b[at:at + n]
class Picture(icons.Picture):
    def __init__(s, disc, at, **o):
        head = disc.read(at, 12)
        if head[:4] == b'DFS\1':
            size, packed = struct.unpack('<2I', head[4:]); disc, at = Unpacked(unpack(disc.read(at + 12, packed) + bytes(64), size)), 0
        super().__init__(disc, at, **o)

FACES = (CIRCLE, SQUARE, TRIANGLE, CROSS)
def whole(slot, cx, cy, r): return D(slot, cx, cy, r, ring=.86)
def pad(slot, x, y, w, h, inside, text): return key(slot, x, y, w, h, inside, text, fill=(94, 94, 94))
WINDOW = dict(fill=(78, 75, 60))
PICTURES = [
    # Key Config: the rims tell the players and the chosen button apart, so only what is in them changes
    (0x7733000, [D(CIRCLE, 288, 16, 12), D(CROSS, 368, 16, 12)] + [D(s, x + 48 * i, y, 16.6, **LIT) for x, y in ((24, 56), (216, 56), (24, 104)) for i, s in enumerate(FACES)] +
     [pad(s, 194 + 48 * i, 87, 44, 34, (4, 4, 40, 30), (28, 17)) for i, s in enumerate((L1, L2, R1, R2))], {}),
    (0x793B800, [D(s, x, y, 12.6, **WINDOW) for x, y in ((478, 101.5), (691, 93.3), (262, 325.5)) for s, y in ((CIRCLE, y), (CROSS, y + 31))], {}),   # the windows of Replay
    (0x7550800, [D(CIRCLE, 11, 418, 10, n=22)], dict(only='ja')), (0x7550800, [D(CIRCLE, 21.2, 417, 10)], dict(only='en')),                                 # list of the stories
    (0x7D05000, [whole(SQUARE, 179.5, 107, 27.5)], dict(only='ja')), (0x7D05000, [whole(SQUARE, 191.7, 107, 26)], dict(only='en')),
    (0x7D66800, [whole(CROSS, 171.3, 106, 26.8)], dict(only='ja')), (0x7D66800, [whole(CROSS, 200.5, 106.6, 24)], dict(only='en')),
    (0x7D87000, [whole(SQUARE, 161.5, 122, 17)], dict(only='ja')), (0x7D87000, [whole(SQUARE, 171.6, 129.4, 16.6)], dict(only='en')),
    (0x7DA7800, [whole(CROSS, 207, 127, 16.4)], dict(only='ja')), (0x7DA7800, [whole(CROSS, 201.8, 128.8, 16.2)], dict(only='en')),
    (0x7E4A000, [whole(CIRCLE, 120.7, 105.8, 18)], dict(only='ja')), (0x7E4A000, [whole(CIRCLE, 112.4, 106.8, 17.4)], dict(only='en')),
    (0x7E6A800, [pad(s, x, 107, 33, 26, (3, 4, 32, 22), (22, 13)) for s, x in ((L1, 98), (R1, 147))], dict(only='ja')),
    (0x7E6A800, [pad(s, x, 113, 33, 24, (3, 4, 32, 21), (22, 13)) for s, x in ((L1, 92), (R1, 141))], dict(only='en')),
]
if __name__ == '__main__': main(PICTURES, [], Picture)
