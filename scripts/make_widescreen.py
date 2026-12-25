"""Writes patches/widescreen/SLPS-25441.txt: the 16:9 camera, and a small routine that keeps 2D parts in their 4:3 shape.

The routine sits in memory the game does not use. A class's draw function in its virtual table is replaced by an entry that calls the
real one, then goes over the packets it has just added to the game's 2D buffer and moves every x to 3/4 of its distance from the
middle of the screen. Only the three packet kinds of the game's 2D functions are touched
(sprite 34F4D0, strip 3507A8, strip in one colour)."""
import re, sys
from pathlib import Path
ROOT = Path(__file__).parent.parent
CAVE = 0xF0000
# virtual table slot (or another word that holds a function), the function the game has there, what becomes of a picture as large as the screen, what it draws
HUD, WIDE, WINGS = 0, 1, 2
DRAWS = [
    (0x47A3C0, 0x244EF8, HUD, 'CEffGameCockpit: health bars, timer, names, faces'),
    (0x47A3F0, 0x24A290, HUD, 'CEffGameMessage: FIGHT!, K.O. and the other words over the fight'),
    (0x47AA80, 0x2A3A10, HUD, 'CPauseMenu'),
    (0x47AAF8, 0x2A9408, HUD, 'Practice_Menu_Control'),
    (0x47A9E0, 0x29CE20, WINGS, 'CMtitle: main menu'),
    (0x47AA10, 0x29FAB0, WINGS, 'COption'),
    (0x47ACA0, 0x2B68B8, WIDE, 'CStorySelect: list of missions'),
    (0x47A768, 0x262790, WIDE, 'CSelect: characters and arena'),
    (0x47A338, 0x23E7F8, WIDE, 'CCustom'),
    (0x47AC10, 0x2B0420, WIDE, 'CReplaySelect'),
    (0x47A920, 0x292778, WIDE, 'CLoading: VS'),
    (0x3B58D4, 0x21ACC8, WINGS, 'title, film and briefing of a mission (the function of a task, which the game puts there at start)'),
    (0x47A990, 0x299640, WINGS, 'CMisnIntro: briefing'),
    (0x47A9C0, 0x299EA0, WINGS, 'Eff_MisnTitle'),
    (0x47C290, 0x326760, WINGS, 'CMTitleD'),
    (0x47C2D0, 0x3287F8, WIDE, 'CEffValuation: marks after a mission'),
    (0x47C248, 0x324628, WIDE, 'CHiddenElement: something new has appeared'),
    (0x47A2D0, 0x234660, WIDE, 'MemoryCardAutoLoad'),
    (0x47A2F0, 0x234150, WIDE, 'MemoryCardAutoSave'),
]
R = {n: i for i, n in enumerate('zero at v0 v1 a0 a1 a2 a3 t0 t1 t2 t3 t4 t5 t6 t7 s0 s1 s2 s3 s4 s5 s6 s7 t8 t9 k0 k1 gp sp fp ra'.split())}
# The sides of a WINGS picture: its own edge mirrored, laid over itself PASSES times a little apart (which blurs it), dark outwards.
def spread(i, base):
    f, r = 1, 0
    while i: f /= base; r += f * (i % base); i //= base
    return r * 2 - 1
PASSES = [(round(26 * spread(i, 2)), round(22 * spread(i, 3))) for i in range(1, 25)]
TABLE = CAVE + 0x700
CODE = f"""
common:
    addiu sp, sp, -64
    sd    ra, 0(sp)
    sd    s0, 8(sp)
    sw    t8, 16(sp)
    lui   t7, 0x43
    jalr  t9
    lw    s0, -6868(t7)     # where the 2D buffer (42E520) goes on
    lui   t7, 0x43
    lw    t6, -6868(t7)
    ori   t5, zero, 0x8000  # the middle of the screen, 2048.0
    lw    a3, 16(sp)
packet:
    sltu  t0, s0, t6
    beq   t0, zero, done
    lw    t1, 0x14(s0)      # GIF tag: number of registers and REGLIST
    srl   t1, t1, 26
    addiu t0, zero, 0x21    # sprite: 8 registers, 2 corners 16 bytes apart
    beq   t1, t0, sprite
    addiu t2, s0, 0x40      # first XYZ2
    addiu t3, zero, 0x18    # strip: 14 registers, 4 corners 24 bytes apart
    addiu t0, zero, 0x39
    beq   t1, t0, corner
    addiu t4, zero, 4
    addiu t3, zero, 0x10    # strip in one colour: 12 registers, 4 corners 16 bytes apart
    addiu t0, zero, 0x31
    beq   t1, t0, corner
    addiu t2, s0, 0x40
    addiu t0, zero, 0x19    # area in one colour: 6 registers, 4 corners 8 bytes apart
    bne   t1, t0, next
    addiu t2, s0, 0x30
    beq   a3, zero, next
    addiu t3, zero, 8
    lhu   t0, 0x32(s0)      # over the whole height (a fade, or a dimmed screen in one piece or in 20 strips) it stays
    ori   t1, zero, 0x7900
    bne   t0, t1, corner
    lhu   t0, 0x42(s0)      # a fade ends at 0x8700, a dimmed screen at 0x9700
    ori   t1, zero, 0x8700
    sltu  t0, t0, t1
    beq   t0, zero, next
    nop
corner:
    lhu   t0, 0(t2)
    subu  t0, t0, t5
    sll   t8, t0, 1
    addu  t0, t0, t8
    sra   t0, t0, 2
    addu  t0, t0, t5
    sh    t0, 0(t2)
    addiu t4, t4, -1
    bne   t4, zero, corner
    addu  t2, t2, t3
next:
    lhu   t1, 0(s0)         # DMA tag: size in 16 bytes
    addiu t1, t1, 1
    sll   t1, t1, 4
    beq   zero, zero, packet
    addu  s0, s0, t1
done:
    ld    s0, 8(sp)
    ld    ra, 0(sp)
    jr    ra
    addiu sp, sp, 64
sprite:
    beq   a3, zero, squeeze
    lhu   t0, 0x42(s0)      # a picture as high as the screen that touches a side: the background
    ori   t1, zero, 0x7900
    bne   t0, t1, squeeze
    lhu   t0, 0x52(s0)
    ori   t1, zero, 0x8700
    bne   t0, t1, squeeze
    lhu   a1, 0x40(s0)
    xori  a1, a1, 0x6C00    # 0 at the left side
    lhu   a2, 0x50(s0)
    xori  a2, a2, 0x9400    # 0 at the right side
    beq   a1, zero, background
    nop
    bne   a2, zero, squeeze
    nop
background:
    addiu t0, zero, 1
    beq   a3, t0, next      # stays as wide as the screen
    sw    a2, 20(sp)
    bne   a1, zero, right
    lhu   a1, 0x38(s0)
    addiu a1, a1, 0x240     # 36 pixels in, so that no pass leaves the picture
    addiu a2, a1, 0x500
    ori   t8, zero, 0x6C00
    jal   wing
    ori   t9, zero, 0x7118  # over the first 1.5 pixels, which are garbage in the films
right:
    lw    t0, 20(sp)
    bne   t0, zero, squeeze
    lhu   a1, 0x48(s0)
    addiu a1, a1, -0x240
    addiu a2, a1, -0x500
    ori   t8, zero, 0x9400
    jal   wing
    ori   t9, zero, 0x8EE8
squeeze:
    addiu t2, s0, 0x40
    addiu t3, zero, 0x10
    beq   zero, zero, corner
    addiu t4, zero, 2
# a1, a2: U at the picture and at the side of the screen; t9, t8: the same for X
wing:
    sd    v0, 24(sp)
    sd    v1, 32(sp)
    sd    s1, 40(sp)
    sd    s2, 48(sp)
    # Linked behind the last packet of the same depth, which has no next one yet. The game keeps that one's address in a table by
    # depth (42E528); the 2D pictures are near 2058. Were it not there, the sides stay black.
    addu  a0, s0, zero
chain:
    lw    t0, 4(a0)
    beq   t0, zero, end
    nop
    beq   zero, zero, chain
    addu  a0, t0, zero
end:
    lui   t7, 0x43
    lw    t2, -6872(t7)
    ori   t3, zero, 0x8000
    addu  t2, t2, t3
    addiu t3, t2, 0x400
find:
    lw    t0, 4(t2)
    beq   t0, a0, link
    nop
    addiu t2, t2, 8
    bne   t2, t3, find
    nop
    beq   zero, zero, unlinked
    nop
link:
    addu  v0, t2, zero
    lw    t3, -6868(t7)
    sw    t3, 4(a0)
    lui   s1, {TABLE >> 16}
    ori   s1, s1, {TABLE & 0xFFFF}
    addiu s2, zero, {len(PASSES)}
pass:
    addu  a0, t3, zero
    addiu t3, a0, 0x90
    addiu s2, s2, -1
    bne   s2, zero, more
    addu  t1, t3, zero
    addu  t1, zero, zero
more:
    lui   t0, 0x2000        # DMA tag: 8, next
    ori   t0, t0, 8
    sw    t0, 0(a0)
    sw    t1, 4(a0)
    sd    zero, 8(a0)
    ori   t0, zero, 0x8001  # GIF tag: PRIM, TEX0, 4 corners with a colour each
    sw    t0, 0x10(a0)
    lui   t0, 0xE400
    sw    t0, 0x14(a0)
    lui   t0, 0x4314
    ori   t0, t0, 0x3160
    sw    t0, 0x18(a0)
    lui   t0, 0x43
    ori   t0, t0, 0x1431
    sw    t0, 0x1C(a0)
    ld    t0, 0x20(s0)
    addiu t0, t0, 6         # from sprite to shaded strip
    sd    t0, 0x20(a0)
    ld    t0, 0x28(s0)
    sd    t0, 0x28(a0)
    lw    t0, 0x30(s0)      # colours: half at the picture, an eighth at the side; opacity 1, 1/2, 1/3 ... for an even mix
    srl   t1, t0, 24
    lw    t4, 4(s1)
    mult  t1, t1, t4
    srl   t1, t1, 7
    sll   t1, t1, 24
    srl   t4, t0, 1
    lui   t7, 0x7F
    ori   t7, t7, 0x7F7F
    and   t4, t4, t7
    or    t4, t4, t1
    srl   t0, t0, 3
    lui   t7, 0x1F
    ori   t7, t7, 0x1F1F
    and   t0, t0, t7
    or    t0, t0, t1
    sw    t0, 0x30(a0)
    sw    t4, 0x48(a0)
    sw    t0, 0x60(a0)
    sw    t4, 0x78(a0)
    lh    t1, 0(s1)         # texture: moved a little in each pass
    addu  t0, a2, t1
    sh    t0, 0x38(a0)
    sh    t0, 0x68(a0)
    addu  t0, a1, t1
    sh    t0, 0x50(a0)
    sh    t0, 0x80(a0)
    lh    t1, 2(s1)
    lhu   t0, 0x3A(s0)
    addiu t0, t0, 0x180
    addu  t0, t0, t1
    sh    t0, 0x3A(a0)
    sh    t0, 0x52(a0)
    lhu   t0, 0x4A(s0)
    addiu t0, t0, -0x180
    addu  t0, t0, t1
    sh    t0, 0x6A(a0)
    sh    t0, 0x82(a0)
    sh    t8, 0x40(a0)
    sh    t9, 0x58(a0)
    sh    t8, 0x70(a0)
    sh    t9, 0x88(a0)
    lhu   t0, 0x42(s0)
    sh    t0, 0x42(a0)
    sh    t0, 0x5A(a0)
    lhu   t0, 0x52(s0)
    sh    t0, 0x72(a0)
    sh    t0, 0x8A(a0)
    lw    t0, 0x34(s0)      # Q
    lw    t1, 0x44(s0)      # Z
    sw    t0, 0x34(a0)
    sw    t0, 0x4C(a0)
    sw    t0, 0x64(a0)
    sw    t0, 0x7C(a0)
    sw    t1, 0x44(a0)
    sw    t1, 0x5C(a0)
    sw    t1, 0x74(a0)
    sw    t1, 0x8C(a0)
    sw    zero, 0x3C(a0)
    sw    zero, 0x54(a0)
    sw    zero, 0x6C(a0)
    sw    zero, 0x84(a0)
    bne   s2, zero, pass
    addiu s1, s1, 8
    sw    a0, 4(v0)
    lui   t7, 0x43
    sw    t3, -6868(t7)
unlinked:
    ld    v0, 24(sp)
    ld    v1, 32(sp)
    ld    s1, 40(sp)
    jr    ra
    ld    s2, 48(sp)
"""
# The Tutorial's text box and its text have no class of their own: the game calls 2B9848, which draws each part with the function for
# parts (2A7AA8). That one goes through a jump table by the part's anchor before it works out the corners. Here the table leads to an
# entry per anchor, which narrows the part (t4: width, 24(sp): x) when the Tutorial asked for it, and goes on where the game does.
JUMPS, ANCHORS = 0x493F0C, [0x2A80D0, 0x2A7C24, 0x2A80E0, 0x2A80F8, 0x2A8118, 0x2A8144, 0x2A8168, 0x2A8180, 0x2A81A8]
PART = CAVE + 0xA00
PART_CODE = """
    lw    t7, 0xC8(sp)      # who called
    lui   t6, 0x2B
    ori   t6, t6, 0x9848
    subu  t7, t7, t6
    addiu t6, zero, 0x22D8  # up to 2BBB20
    sltu  t7, t7, t6
    beq   t7, zero, go
    lw    t5, 0x24(sp)
    sll   t6, t5, 1
    addu  t5, t5, t6
    sra   t5, t5, 2
    addiu t5, t5, 80        # 320 + (x - 320) * 3/4
    sw    t5, 0x24(sp)
    sll   t6, t4, 1
    addu  t4, t4, t6
    sra   t4, t4, 2
go:
    jr    t9
    nop
"""
def assemble(text, base):
    lines, labels = [], {}
    for l in text.splitlines():
        l = l.split('#')[0].strip()
        if l.endswith(':'): labels[l[:-1]] = base + 4 * len(lines)
        elif l: lines.append(l)
    out = []
    for i, l in enumerate(lines):
        op, *a = re.split(r'[\s,()]+', l.rstrip(')')); pc = base + 4 * i
        n = lambda s: int(s, 0) & 0xFFFF
        br = lambda s: (labels[s] - pc - 4 >> 2) & 0xFFFF
        I = {'addiu': 9, 'andi': 12, 'ori': 13, 'xori': 14}; M = {'lh': 33, 'lw': 35, 'lhu': 37, 'sh': 41, 'sw': 43, 'ld': 55, 'sd': 63}; S = {'addu': 33, 'subu': 35, 'and': 36, 'or': 37, 'sltu': 43}; H = {'sll': 0, 'srl': 2, 'sra': 3}
        if op == 'nop': w = 0
        elif op in I: w = I[op] << 26 | R[a[1]] << 21 | R[a[0]] << 16 | n(a[2])
        elif op in M: w = M[op] << 26 | R[a[2]] << 21 | R[a[0]] << 16 | n(a[1])
        elif op in S: w = R[a[1]] << 21 | R[a[2]] << 16 | R[a[0]] << 11 | S[op]
        elif op in H: w = R[a[1]] << 16 | R[a[0]] << 11 | int(a[2]) << 6 | H[op]
        elif op == 'lui': w = 15 << 26 | R[a[0]] << 16 | n(a[1])
        elif op in ('beq', 'bne'): w = (4 if op == 'beq' else 5) << 26 | R[a[0]] << 21 | R[a[1]] << 16 | br(a[2])
        elif op == 'jal': w = 3 << 26 | labels[a[0]] >> 2
        elif op == 'mult': w = R[a[1]] << 21 | R[a[2]] << 16 | R[a[0]] << 11 | 24
        elif op == 'jr': w = R[a[0]] << 21 | 8
        elif op == 'jalr': w = R[a[0]] << 21 | 31 << 11 | 9
        elif op == 'j': w = 2 << 26 | int(a[0], 0) >> 2
        else: raise ValueError(l)
        out.append(w)
    return out
def main():
    out = ["""# Ultraman Fighting Evolution 3 (SLPS-25441): true 16:9, for --widescreen-patches. Written by scripts/make_widescreen.py.
# The camera's idea is Little Giant's patch for PCSX2, which changes the horizontal scale (1.0 to 0.75) where the game reads it at
# start. Here the live camera is changed, so the switch works while the game runs and with quick saves from either mode.
# place address bytes 16:9 4:3
1 4134f4 4 3f400000 3f800000
# The camera's matrix has scale x focal length in it, and the game only works it out again when the camera changes.
product 413400 4134f0 4134f4
# The 2D parts keep their 4:3 shape. The routine is there in both modes: the switch can fall in the middle of it."""]
    entries = CAVE + 0x800
    put = lambda at, words: out.extend(f'1 {at + 4 * i:x} 4 {w:08x} {w:08x}' for i, w in enumerate(words))
    code = assemble(CODE, CAVE)
    assert len(code) * 4 <= TABLE - CAVE, len(code) * 4
    put(CAVE, code)
    put(TABLE, [w for i, (x, y) in enumerate(PASSES) for w in ((x * 16 & 0xFFFF) | (y * 16 & 0xFFFF) << 16, 128 // (i + 1))])
    for i, (slot, fn, mode, what) in enumerate(DRAWS):
        at = entries + 16 * i
        out.append(f'# {what}')
        put(at, assemble(f'lui t9, {fn >> 16}\nori t9, t9, {fn & 0xFFFF}\nj {CAVE}\naddiu t8, zero, {mode}', at))
        out.append(f'1 {slot:x} 4 {at:08x} {fn:08x}')
    assert entries + 16 * len(DRAWS) <= PART
    out.append("# the Tutorial's text box")
    code = assemble(PART_CODE, PART)
    put(PART, code)
    for i, to in enumerate(ANCHORS):
        at = PART + 0x80 + 16 * i
        put(at, assemble(f'lui t9, {to >> 16}\nori t9, t9, {to & 0xFFFF}\nj {PART}\nnop', at))
        out.append(f'1 {JUMPS + 4 * i:x} 4 {at:08x} {to:08x}')
    Path(sys.argv[1] if len(sys.argv) > 1 else ROOT / 'patches/widescreen/SLPS-25441.txt').write_text('\n'.join(out) + '\n', newline='\n')
if __name__ == '__main__': main()
