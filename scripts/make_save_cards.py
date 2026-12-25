"""make_save_cards.py <folder with the .xps files>: the 100% saves (SharkPort files) -> patches/saves/<serial>.ps2, one formatted 8 MB PS2 memory card
each, which the launcher offers as the slot "100% Complete". The card format is Sony's as PCSX2 stores it: 16384 pages of 512 bytes and 16 spare ones."""
import os, struct, sys

PAGE, CLUSTER, CARD = 512, 1024, 8192          # bytes, bytes, clusters
FIRST, COUNT, END = 41, 8135, 0xFFFFFFFF       # allocatable clusters start and number, end of a chain
USED = 0x80000000

def sharkport(path):
    """The save's folder and files: (name, mode, created, modified, data)."""
    b = open(path, 'rb').read()
    assert b[:17] == b'\x0d\0\0\0SharkPortSave', 'not a SharkPort save'
    at = 21
    for _ in range(3):
        at += 4 + struct.unpack_from('<I', b, at)[0]
    at += 4
    def entry(at):
        head, name, size, mode, created, modified = struct.unpack_from('<H64sI8xH2x8s8s', b, at)
        return at + head, name.split(b'\0')[0], size, mode >> 8 | (mode & 255) << 8, created, modified
    at, name, size, mode, created, modified = entry(at)
    folder, files = (name, mode, created, modified), []
    for _ in range(size - 2):
        at, name, size, mode, created, modified = entry(at)
        assert at + size <= len(b)
        files.append((name, mode, created, modified, b[at:at + size]))
        at += size
    return folder, files

def ecc(chunk):
    """The three check bytes of 128 bytes."""
    parity = lambda x: bin(x).count('1') & 1
    column = 0
    line0 = line1 = 0
    for i, x in enumerate(chunk):
        for bit, mask in enumerate((0x55, 0x33, 0x0F, 0, 0xAA, 0xCC, 0xF0)):
            column ^= parity(x & mask) << bit
        if parity(x):
            line0 ^= ~i & 0x7F
            line1 ^= i
    return bytes((~column & 0x77, ~line0 & 0x7F, ~line1 & 0x7F))

def dirent(mode, length, created, cluster, entry, modified, name):
    return (struct.pack('<HHI8sII8sI28x', mode, 0, length, created, cluster, entry, modified, 0) + name.ljust(32, b'\0')).ljust(512, b'\0')

def card(folder, files):
    clusters = {}
    fat = [0x7FFFFFFF] * COUNT
    free = 1
    def chain(data):
        nonlocal free
        n, first = (len(data) + CLUSTER - 1) // CLUSTER, free
        for i in range(n):
            clusters[FIRST + free] = data[i * CLUSTER:(i + 1) * CLUSTER].ljust(CLUSTER, b'\0')
            fat[free] = USED | (free + 1) if i < n - 1 else END
            free += 1
        return first if n else END
    name, mode, created, modified = folder
    # The folder comes first, so its own chain is laid out before its files.
    size = len(files) + 2
    start = free
    chain(b'\0' * (size * 512))
    entries = [dirent(0x8427, 0, created, 0, 2, modified, b'.'), dirent(0x8427, 0, created, 0, 0, modified, b'..')]
    for n, m, c, d, data in files:
        entries.append(dirent(m, len(data), c, chain(data), 0, d, n))
    table = b''.join(entries)
    for i in range((len(table) + CLUSTER - 1) // CLUSTER):
        clusters[FIRST + start + i] = table[i * CLUSTER:(i + 1) * CLUSTER].ljust(CLUSTER, b'\0')
    root = [dirent(0x8427, 3, created, 0, 0, modified, b'.'), dirent(0xA426, 0, created, 0, 0, modified, b'..'), dirent(mode, size, created, start, 0, modified, name)]
    fat[0] = USED | free
    clusters[FIRST] = root[0] + root[1]
    clusters[FIRST + free] = root[2].ljust(CLUSTER, b'\0')
    fat[free] = END
    # Cluster 8 lists the 32 clusters of the table.
    words = fat + [END] * (32 * 256 - COUNT)
    clusters[8] = struct.pack('<256I', *[9 + i for i in range(32)], *[END] * 224)
    for i in range(32):
        clusters[9 + i] = struct.pack('<256I', *words[i * 256:(i + 1) * 256])
    head = b'Sony PS2 Memory Card Format 1.2.0.0\0\0\0\0\0' + struct.pack('<HHHHIIIIII8x', PAGE, 2, 16, 0xFF00, CARD, FIRST, COUNT, 0, 1023, 1022)
    head += struct.pack('<32I', 8, *[0] * 31) + struct.pack('<32I', *[END] * 32) + bytes((2, 0x2B))
    clusters[0] = head.ljust(PAGE, b'\0') + b'\xff' * PAGE
    out = bytearray()
    blank = b'\xff' * 528
    for c in range(CARD):
        for half in range(2):
            page = clusters[c][half * PAGE:(half + 1) * PAGE] if c in clusters else None
            if page is None or page == b'\xff' * PAGE:
                out += blank
            else:
                out += page + b''.join(ecc(page[i:i + 128]) for i in range(0, 512, 128)) + b'\0' * 4
    return bytes(out)

def main():
    out = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'patches', 'saves')
    os.makedirs(out, exist_ok=True)
    for serial, game in (('SLPS-25155', '2'), ('SLPS-25441', '3'), ('SLPS-25529', 'Rebirth')):
        folder, files = sharkport(os.path.join(sys.argv[1], f'Ultraman Fighting Evolution {game}.xps'))
        print(serial, folder[0].decode(), hex(folder[1]), [(f[0].decode(), hex(f[1]), len(f[4])) for f in files])
        open(os.path.join(out, serial + '.ps2'), 'wb').write(card(folder, files))

if __name__ == '__main__':
    main()
