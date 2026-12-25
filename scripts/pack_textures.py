"""pack_textures.py <texconv.exe>: patches/textures (PNG, the originals) -> patches/textures-packed, which is what players download.
BC7 (DDS) takes half the room of PNG and loads faster. BC7 can miss the transparency at the edges of leaves, wires and the like, so a picture
stays PNG when more than KEEP percent of its pixels are off by more than 8 of 128 there, or when PNG is smaller than zipped DDS. Needs Pillow, numpy and Microsoft's texconv (DirectXTex)."""
import os, shutil, subprocess, sys, zlib
from concurrent.futures import ProcessPoolExecutor
import numpy as np
from PIL import Image

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'patches')
KEEP = 0.5

def judge(pair):
    png, dds = pair
    a, b = (np.asarray(Image.open(p).convert('RGBA')).astype(np.int32) for p in pair)
    if (np.abs(a - b)[..., 3] > 8).mean() * 100 > KEEP or len(zlib.compress(open(dds, "rb").read())) >= os.path.getsize(png):
        os.remove(dds)
        shutil.copyfile(png, dds[:-4] + '.png')
        return 1
    return 0

def main():
    texconv = sys.argv[1]
    for serial in sorted(os.listdir(os.path.join(ROOT, 'textures'))):
        source, target = (os.path.join(ROOT, k, serial) for k in ('textures', 'textures-packed'))
        shutil.rmtree(target, ignore_errors=True)
        os.makedirs(target)
        subprocess.run([texconv, '-nologo', '-y', '-f', 'BC7_UNORM', '-m', '1', '-o', target, os.path.join(source, '*.png')], check=True, stdout=subprocess.DEVNULL)
        pairs = [(os.path.join(source, n), os.path.join(target, n[:-4] + '.dds')) for n in sorted(os.listdir(source))]
        with ProcessPoolExecutor(12) as pool:
            kept = sum(pool.map(judge, pairs, chunksize=8))
        size = lambda d: sum(os.path.getsize(os.path.join(d, n)) for n in os.listdir(d)) / 1048576
        print(f'{serial}: {len(pairs)} pictures, {kept} stay PNG, {size(source):.0f} MB -> {size(target):.0f} MB', flush=True)

if __name__ == '__main__':
    main()
