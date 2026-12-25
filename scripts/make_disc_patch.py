"""Writes the difference between two disc images of the same size as a patch for the game's --disc-patch (format: disc.cpp).

make_disc_patch.py <original.iso> <changed.iso> <out.patch> [--table FILE:PROGRAM:OFFSET:COUNT[:BYTES]] [--keep FILE:START:END] [--set FILE:OFFSET:HEX]
The table gives the parts of an archive (16 bytes each if not said, first word the offset), so that a disc with a mod in one part keeps
that part and still gets the others. The program's header (its first sector) is left out.
--keep takes bytes of a file from the original, --set writes others over the changed disc's; both can be given more than once. The game's
code is translated before it runs, so a change to it on the disc does nothing: keep it, and change data instead."""
import argparse, struct
from bisect import bisect_right
from pathlib import Path
import numpy as np
S = 2048
def files(f):
    at = lambda s, n: (f.seek(s * S), f.read(n))[1]
    out = []
    def walk(lba, size, prefix):
        d = at(lba, (size + S - 1) // S * S); i = 0
        while i < size:
            n = d[i]
            if not n: i = (i // S + 1) * S; continue
            l, z = struct.unpack_from('<I4xI', d, i + 2); name = d[i + 33:i + 33 + d[i + 32]]
            if name not in (b'\0', b'\1'):
                p = prefix + name.decode('ascii').split(';')[0]
                walk(l, z, p + '/') if d[i + 25] & 2 else out.append((l, z, p))
            i += n
    v = at(16, S); assert v[1:6] == b'CD001'
    walk(*struct.unpack_from('<I4xI', v, 158), ''); return sorted(out)
def fnv(data):
    h = 0xCBF29CE484222325
    for b in data: h = (h ^ b) * 0x100000001B3 & 0xFFFFFFFFFFFFFFFF
    return h
def header(groups, runs, tables, F, sectors):
    # Only the files the patch changes: the game's own names, by which the engine finds them in an image laid out differently.
    used = [f for f in F if any(f[0] <= s < f[0] + (f[1] + S - 1) // S for s in sectors)]
    names = b''.join(struct.pack('<2I56s', l, (z + S - 1) // S, p.upper().encode('ascii')) for l, z, p in used); assert all(len(f[2]) < 56 for f in used)
    return b'DISCPAT2' + struct.pack('<4I', groups, runs, len(used), 0) + tables + names
def main():
    p = argparse.ArgumentParser(); p.add_argument('original'); p.add_argument('changed'); p.add_argument('out'); p.add_argument('--table'); p.add_argument('--keep', action='append', default=[]); p.add_argument('--set', action='append', default=[]); a = p.parse_args()
    size = Path(a.original).stat().st_size; assert size == Path(a.changed).stat().st_size and size % S == 0, 'the images must have the same size'
    with open(a.original, 'rb') as x, open(a.changed, 'rb') as y:
        F = files(x); assert F == files(y), 'the files must be in the same places'
        starts = [f[0] for f in F]; by_name = {f[2]: f for f in F}
        parts, archive = [], None
        if a.table:
            archive, program, off, count, each = (a.table + ':16').split(':')[:5]; each = int(each); x.seek(by_name[program][0] * S + int(off, 0))
            t = x.read(each * int(count)); parts = sorted({by_name[archive][0] + struct.unpack_from('<I', t, each * i)[0] // S for i in range(int(count))})
        over = []   # (place on the disc, bytes) to use in place of the changed disc's
        for k in a.keep: name, start, end = k.split(':'); at = by_name[name][0] * S; x.seek(at + int(start, 0)); over.append((at + int(start, 0), x.read(int(end, 0) - int(start, 0))))
        for k in a.set: name, off, v = k.split(':'); over.append((by_name[name][0] * S + int(off, 0), bytes.fromhex(v)))
        def changed(at, n):
            y.seek(at); d = bytearray(y.read(n))
            for o, v in over:
                i, j = max(o, at), min(o + len(v), at + n)
                if i < j: d[i - at:j - at] = v[i - o:j - o]
            return d
        sectors = []
        for at in range(0, size, 64 << 20):
            x.seek(at); n = min(64 << 20, size - at)
            d = np.frombuffer(x.read(n), np.uint8) != np.frombuffer(changed(at, n), np.uint8)
            sectors += [int(i) + at // S for i in np.flatnonzero(d.reshape(-1, S).any(1))]
        boot = {f[0] for f in F if f[2].startswith(('SLPS', 'SCPS', 'SLUS', 'SLES'))}
        groups = []; last = None
        for s in sectors:
            if s in boot: continue
            f = F[bisect_right(starts, s) - 1]; assert s < f[0] + (f[1] + S - 1) // S, f'sector {s} is in no file'
            part = parts[bisect_right(parts, s) - 1] if f[2] == archive else None
            # Without a table a new part starts after a gap of 1 MB: one film, not a run of pictures.
            if last and (last[1], last[2]) == (f[2], part) and (part is not None or s - last[0] <= 512):
                if s == last[0] + 1: groups[-1][-1][1] += 1
                else: groups[-1].append([s, 1])
            else: groups.append([[s, 1]])
            last = (s, f[2], part)
        runs, table, data = [], b'', 0
        for g in groups:
            n = sum(c for _, c in g); step = max(1, n // 64) if n > 2048 else 1
            every = [s + i for s, c in g for i in range(c)][::step]; h = b''
            for s in every: x.seek(s * S); h += x.read(S)
            table += struct.pack('<4IQ', len(runs), len(g), step, 0, fnv(h))
            for s, c in g: runs.append((s, c, data)); data += c
        head = header(len(groups), len(runs), table + b''.join(struct.pack('<3I', *r) for r in runs), F, {r[0] for r in runs})
        Path(a.out).parent.mkdir(parents=True, exist_ok=True)
        with open(a.out, 'wb') as o:
            o.write(head + b'\0' * (-len(head) % S))
            for s, c, _ in runs:
                x.seek(s * S); o.write((np.frombuffer(x.read(c * S), np.uint8) ^ np.frombuffer(changed(s * S, c * S), np.uint8)).tobytes())
        print(f'{len(groups)} parts, {len(runs)} runs, {data * S / 1e6:.1f} MB -> {a.out}')
if __name__ == '__main__': main()
