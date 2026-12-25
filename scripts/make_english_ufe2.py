"""Makes UFE2's English patch from the original disc and the translated one, with what the port needs on top (needs numpy).
make_english_ufe2.py <original.iso> <english.iso> [out.patch]

- The translation moves three pieces of the "Not enough free space" message by changing code. The port's code is translated from
  the original program, so that part stays as it was, and the table of the message's pieces (data) gives the same layout instead.
- The Replay screen cut the names to the width of the Japanese ones ("Gomora" was "Gomo"): both width tables are measured anew."""
import struct, sys
from pathlib import Path
import numpy as np
import make_disc_patch as patch
PROGRAM, ARCHIVE, ENTRIES, COUNT = 'SLPS_251.55', 'FILE.BIN', 0x2249d0, 940
VA = 0x1FF000                       # address minus place in the program's file
PIECES = 0x3DA380 - VA              # 12 bytes each: u, v, width, height, palette
BLANK = struct.pack('<4H', 330, 608, 26, 32)
NAMES = (0x5AB7D8 - VA, 797, 32), (0x5AB858 - VA, 795, 23)   # 16 times (v, width); the picture with the names; height of a line

def name_widths(program, disc, archive):
    """The new widths as (place in the program, bytes), measured in the name pictures of an open disc whose archive starts at sector `archive`."""
    put = []
    for table, entry, high in NAMES:
        place, _, size = struct.unpack_from('<3I', program, ENTRIES + 12 * entry); disc.seek(archive * patch.S + place); d = disc.read(size)
        assert d[:4] == b'POM\0' and struct.unpack_from('<2I', d, 4) in ((512, 256), (256, 512))
        p = np.frombuffer(d, np.uint8, 0x10000, size - 0x10000); p = np.stack([p & 15, p >> 4], 1).reshape(512, 256)
        for k in range(16):
            v, _ = struct.unpack_from('<2i', program, table + 8 * k); assert v % high == 0 and v < 16 * high
            used = np.flatnonzero((p[v:v + high] != p[511, 255]).any(0)); put.append((table + 8 * k + 4, struct.pack('<i', int(used[-1]) + 3)))
    return put

def main():
    original, english = sys.argv[1:3]; out = sys.argv[3] if len(sys.argv) > 3 else str(Path(__file__).parent.parent / 'patches/english/SLPS-25155.patch')
    with open(original, 'rb') as x, open(english, 'rb') as y:
        at = {f[2]: f for f in patch.files(x)}; x.seek(at[PROGRAM][0] * patch.S); program = x.read(at[PROGRAM][1])
        put = [(PIECES + 12 * 43 + 4, struct.pack('<H', 214))]   # "KB of free" goes on to "space.)", which is next to it in the picture
        put += [(PIECES + 12 * i, BLANK) for i in (40, 41, 44)]
        put += name_widths(program, y, at[ARCHIVE][0])
    sys.argv = ['make_disc_patch.py', original, english, out, '--table', f'{ARCHIVE}:{PROGRAM}:{ENTRIES}:{COUNT}:12', '--keep', f'{PROGRAM}:0x1000:0x1c1c14']
    for o, v in put: sys.argv += ['--set', f'{PROGRAM}:{o}:{v.hex()}']
    patch.main()
if __name__ == '__main__': main()
