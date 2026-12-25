"""Writes patches/widescreen/SLPS-25155.txt (Ultraman Fighting Evolution 2): the 16:9 camera, and the routine that keeps 2D parts in
their 4:3 shape. It is the one of make_widescreen_rebirth.py, for the game queues its drawing in the same way, with the changes below. 2D
parts are at depth 2058 and up, a film at depth 0. The table of lists hangs on an object whose address is at gp - 37C4."""
import sys
from pathlib import Path
from make_widescreen import assemble, PASSES
from make_widescreen_rebirth import routine, ROOT, CAVE, WIDE, WINGS, EDGE, SELECT
PAGES, LAYERS = 5, 6    # pages of 512 + 128 pixels side by side that can slide, each with its own sides; the first large picture as WIDE, the one on it squeezed
TABLE = CAVE + 0x1000   # data; the strip of assprite is from +C0, the entries of the scenes from +100
# virtual table slot, the function the game has there, what becomes of a picture as large as the screen (see make_widescreen_rebirth.py), what it is
SCENES = [
    (0x5F88A4, 0x2028B0, WIDE, 'MemoryCardAutoLoad'),
    (0x5F88D4, 0x202548, WIDE, 'MemoryCardAutoSave'),
    (0x5F8C64, 0x217558, WIDE, 'CStorySelect'),
    (0x5FA6BC, 0x297680, WIDE, 'CGame: fights'),
    (0x5FA704, 0x2AB100, WIDE, 'CGameCtlBTask: Battle Mode'),
    (0x5FA74C, 0x2AB408, WIDE, 'CGameCtlCTask: list of the stories, runs the other modes'),
    (0x5FA794, 0x2AC0F8, WIDE, 'CGameCtlUTask: Ultra Mode'),
    (0x5FA7DC, 0x2AC3D8, WIDE, 'CGameCtlVTask: VS'),
    (0x5FA8D4, 0x2B0BC0, WIDE, 'COpening: the opening film'),
    (0x5FA93C, 0x2B3D10, WIDE, 'PowerOn'),
    (0x5FAA84, 0x2BB828, WINGS, 'CSTitle'),
    (0x5FB90C, 0x2F4028, WIDE, 'CGameCtlDemoTask'),
    (0x5FB954, 0x2F4BC0, WIDE, 'CGameCtlTutoTask'),
    (0x5FB9CC, 0x2F6428, EDGE, 'CLogo'),
    (0x5FBA2C, 0x2F6EF0, WINGS, 'CMtitle: main menu'),
    (0x5FBA5C, 0x2F7D58, PAGES, 'COption'),
    (0x5FBA8C, 0x2FAEA8, PAGES, 'CRanking'),
    (0x5FBABC, 0x2FBD98, SELECT, 'CSelect: characters and arena'),
    (0x5FBAEC, 0x2FE820, EDGE, 'CWarning'),
    (0x5FBB34, 0x300C38, WIDE, 'CFade'),
    (0x5FBB64, 0x300FC0, WINGS, 'CMending: end of a mode'),
    (0x5FD1C4, 0x362520, LAYERS, 'PomSet: replays'),
    (0x5FD17C, 0x35E520, WIDE, 'TaskDefine: tasks that are a function, among them the ones for films and for messages about the memory card'),
]
QUEUE = lambda r: f'lw    {r}, -0x37C4(gp)'
LISTS, FIRST, LEFT, WIDTH, SIDE = 0xC, 2058, 0x6C00, 0x2800, 0x500     # of the screen, and of what 16:9 adds on one side
CHANGES = [
# Two rounds: depth 0, where a film is one picture as large as the screen in whichever scene, then the 2D depths. 80(sp): mode of the second.
('sw    t8, 48(sp)\n', f"""sw    t8, 80(sp)
    addiu t0, zero, {WINGS}
    sw    t0, 48(sp)
    ori   t0, zero, {LEFT}
    sw    t0, 60(sp)
"""),
(f"""    ori   t0, zero, {FIRST * 16}  # the 2D depths
    addu  s1, s1, t0
    addiu s2, s1, 0x100
""", '    addiu s2, s1, 0x10\n'),
('    bne   s1, s2, list\n    nop\n', f"""    bne   s1, s2, list
    lw    t0, 80(sp)
    beq   t0, zero, over
    sw    t0, 48(sp)
    sw    zero, 80(sp)
    {QUEUE('s1')}
    lw    s1, {LISTS}(s1)
    ori   t0, zero, {FIRST * 16}
    addu  s1, s1, t0
    beq   zero, zero, list
    addiu s2, s1, 0x100
over:
"""),
('    sw    s3, 8(s0)\n', '    sw    s3, 8(s0)\n    ori   t5, zero, 0x8000\n'),
('strip:\n    lhu   a1, 0x40(s0)\n', f"""strip:
    lw    t0, 48(sp)
    addiu t1, zero, {PAGES}
    beq   t0, t1, page
    lhu   a1, 0x40(s0)
"""),
# logos and the warning are a strip as wide as the screen
('    beq   t0, t8, packet    # as wide as the screen: stays, also while it moves sideways\n', f"""    lhu   a1, 0x40(s0)
    lhu   a2, 0x70(s0)
    subu  a1, a1, t6
    subu  a2, t7, a2
    and   a1, a1, a2
    srl   a1, a1, 31
    bne   a1, zero, larger
    addiu t4, zero, 4
    lhu   a1, 0x40(s0)
    lhu   a2, 0x70(s0)
    bne   t0, t8, narrower
    addiu t8, zero, {EDGE}
    bne   t1, t8, packet
    nop
    beq   zero, zero, stripbar
    nop
narrower:
"""),
(f'    addiu t1, zero, {EDGE}\n', f"""    addiu t1, zero, {LAYERS}
    bne   t0, t1, notfirst
    addiu t1, t1, 1
    beq   zero, zero, packet
    sw    t1, 48(sp)
notfirst:
    beq   t0, t1, corner
    addiu t4, zero, 2
    addiu t1, zero, {EDGE}
"""),
# a picture larger than the screen, as while the stories load, can be too narrow once squeezed
('\nsprite:\n    addiu t3, zero, 0x10\n    lhu   a1, 0x40(s0)\n', """
sprite:
    addiu t3, zero, 0x10
    lhu   a1, 0x40(s0)
    lhu   a2, 0x50(s0)
    subu  t0, a1, t6
    subu  t1, t7, a2
    and   t0, t0, t1
    srl   t0, t0, 31
    bne   t0, zero, larger
    addiu t4, zero, 2
"""),
# the bar on top of the selection has rounded ends and the score in its middle
('\nbar:\n', f"""
bar:
    lw    t0, 48(sp)
    addiu t1, zero, {SELECT}
    bne   t0, t1, drawnout
    lhu   t0, 0x38(s0)
    lhu   t1, 0x48(s0)
    subu  t0, t1, t0
    addiu t1, zero, {WIDTH}
    beq   t0, t1, topbar
    nop
drawnout:
"""),
]
PAGE = f"""
# A strip on one of the pages of the options: they are as wide as the screen, their pictures 512 + 128. A page keeps its place, and what is
# on it is squeezed towards the middle of the page.
page:
    lhu   a2, 0x70(s0)
    lhu   t0, 0x42(s0)
    lhu   t1, 0x72(s0)
    subu  t0, t1, t0
    srl   t0, t0, 11
    beq   t0, zero, onpage
    subu  t0, a2, a1
    addiu t1, zero, 0x2000
    beq   t0, t1, pageleft
    addiu t1, zero, 0x800
    beq   t0, t1, pageright
    nop
onpage:
    jal   middle
    nop
    beq   zero, zero, corner
    nop
pageleft:
    jal   middle
    sw    a1, 60(sp)
    jal   assprite
    nop
    lhu   a1, 0x38(a3)
    addiu a1, a1, 0x240
    addiu a2, a1, {SIDE}
    lw    t8, 84(sp)
    jal   wing
    addiu t9, t8, {SIDE + 0x18}
    beq   zero, zero, pagepicture
    nop
pageright:
    jal   middle
    nop
    jal   assprite
    nop
    lhu   a1, 0x48(a3)
    addiu a1, a1, -0x240
    addiu a2, a1, {-SIDE}
    lw    t8, 84(sp)
    addiu t8, t8, {WIDTH}
    jal   wing
    addiu t9, t8, {-SIDE - 0x18}
pagepicture:
    lw    t2, 88(sp)
    addiu t2, t2, 0x40
    beq   zero, zero, corner
    addiu t4, zero, 4
# t5: the middle of the page the part s0 is on, 84(sp): its left side. 60(sp) is the left side of one of the pages.
middle:
    lhu   t0, 0x40(s0)
    lw    t8, 60(sp)
further:
    subu  t1, t0, t8
    srl   t1, t1, 31
    beq   t1, zero, nearer
    nop
    beq   zero, zero, further
    addiu t8, t8, {-WIDTH}
nearer:
    subu  t1, t0, t8
    addiu t1, t1, {-WIDTH}
    srl   t1, t1, 31
    bne   t1, zero, found
    nop
    beq   zero, zero, nearer
    addiu t8, t8, {WIDTH}
found:
    sw    t8, 84(sp)
    jr    ra
    addiu t5, t8, {WIDTH // 2}
# a3: the strip s0 in the shape of a sprite, for wing; 88(sp): the strip
assprite:
    sw    s0, 88(sp)
    lui   a3, {TABLE >> 16}
    ori   a3, a3, {(TABLE & 0xFFFF) + 0xA0}
    ld    t0, 0x20(s0)
    addiu t0, t0, 2
    sd    t0, 0x20(a3)
    ld    t0, 0x28(s0)
    sd    t0, 0x28(a3)
    ld    t0, 0x30(s0)
    sd    t0, 0x30(a3)
    ld    t0, 0x38(s0)
    sd    t0, 0x38(a3)
    ld    t0, 0x40(s0)
    sd    t0, 0x40(a3)
    ld    t0, 0x68(s0)
    sd    t0, 0x48(a3)
    ld    t0, 0x70(s0)
    jr    ra
    sd    t0, 0x50(a3)
"""
END = 0x240     # the rounded end, in the picture; 3/4 of it on the screen
pieces = lambda: ''.join(f"""
    ori   t8, zero, {x1}
    ori   t9, zero, {x2}
    ori   a1, zero, {u1}
    jal   piece
    ori   a2, zero, {u2}""" for x1, x2, u1, u2 in [
        (LEFT, LEFT + END * 3 // 4, 8, 8 + END),
        (LEFT + END * 3 // 4, LEFT + SIDE + END * 3 // 4, 8 + END, 8 + END),
        (LEFT + WIDTH - END * 3 // 4, LEFT + WIDTH, 8 + WIDTH - END, 8 + WIDTH),
        (LEFT + WIDTH - SIDE - END * 3 // 4, LEFT + WIDTH - END * 3 // 4, 8 + WIDTH - END, 8 + WIDTH - END)])
TOPBAR = f"""
# The bar on top of the selection: squeezed, its ends once more at the sides of the screen, and the column next to them drawn out between.
topbar:
    addu  a3, s0, zero
{pieces()}
    addiu t2, a3, 0x40
    beq   zero, zero, corner
    addiu t4, zero, 2
# A picture that goes past both sides: squeezed, and its first and last column drawn out to the side where that leaves a gap.
larger:
    addu  a3, s0, zero
    sw    t4, 88(sp)
    lhu   a1, 0x40(s0)
    subu  t0, a1, t5
    sll   t8, t0, 1
    addu  t0, t0, t8
    sra   t0, t0, 2
    addu  t9, t0, t5
    subu  t0, t6, t9
    srl   t0, t0, 31
    beq   t0, zero, largeright
    addu  t8, t6, zero
    lhu   a1, 0x38(a3)
    addiu a1, a1, 0x18
    jal   piece
    addu  a2, a1, zero
largeright:
    lhu   t0, 0x50(a3)
    subu  t0, t0, t5
    sll   t8, t0, 1
    addu  t0, t0, t8
    sra   t0, t0, 2
    addu  t8, t0, t5
    subu  t0, t8, t7
    srl   t0, t0, 31
    beq   t0, zero, largedone
    addu  t9, t7, zero
    lhu   a1, 0x48(a3)
    addiu a1, a1, -0x18
    jal   piece
    addu  a2, a1, zero
largedone:
    addiu t2, a3, 0x40
    beq   zero, zero, corner
    lw    t4, 88(sp)
# A copy of the sprite or strip a3 from x t8 to t9 with its texture from a1 to a2, queued behind s0.
piece:
    {QUEUE('t2')}
    lw    t0, 0x14(t2)
    lw    t1, 0(a3)         # DMA tag: size in 16 bytes
    andi  t1, t1, 0xFF
    addiu t1, t1, 1
    sll   t1, t1, 4
    addu  t1, t1, t0
    sw    t1, 0x14(t2)
    addu  t2, a3, zero
    addu  t4, t0, zero
copypiece:
    ld    a0, 0(t2)
    sd    a0, 0(t4)
    addiu t4, t4, 8
    bne   t4, t1, copypiece
    addiu t2, t2, 8
    sh    t8, 0x40(t0)
    sh    t9, 0x50(t0)
    sh    a1, 0x38(t0)
    sh    a2, 0x48(t0)
    subu  t1, t1, t0
    addiu t1, t1, -0x60
    beq   t1, zero, pieceready
    nop
    sh    t8, 0x60(t0)
    sh    t9, 0x70(t0)
    sh    a1, 0x58(t0)
    sh    a2, 0x68(t0)
pieceready:
    beq   zero, zero, queue
    addu  a0, t0, zero
"""
def code():
    text = routine(QUEUE, LISTS, 0x14, FIRST, -0x30F0, LEFT, TABLE, 0x2000)
    for old, new in CHANGES:
        assert text.count(old) == 1, (text.count(old), old)
        text = text.replace(old, new)
    return text + PAGE + TOPBAR
def main():
    out = ["""# Ultraman Fighting Evolution 2 (SLPS-25155): true 16:9, for --widescreen-patches. Written by scripts/make_widescreen_ufe2.py.
# The camera's idea is Little Giant's patch for PCSX2, which changes the horizontal scale (1.0 to 0.75) in the code that sets the camera
# up. Here the live camera is changed, so the switch works while the game runs and with quick saves from either mode.
# place address bytes 16:9 4:3
1 423934 4 3f400000 3f800000
# The camera's matrix has focal length x scale in it, and the game only works it out again when the camera changes.
product 423840 423930 423934
# The 2D parts keep their 4:3 shape. The routine is there in both modes: the switch can fall in the middle of it."""]
    put = lambda at, words: out.extend(f'1 {at + 4 * i:x} 4 {w:08x} {w:08x}' for i, w in enumerate(words))
    words = assemble(code(), CAVE)
    assert len(words) * 4 <= TABLE - CAVE, len(words) * 4
    assert len(PASSES) * 8 <= 0xC0, len(PASSES)
    assert words[0xDC // 4] == 0x340D8000   # the middle; the launcher changes this word (bare in disc.rs) to draw its backdrops without 2D parts
    put(CAVE, words)
    put(TABLE, [w for i, (x, y) in enumerate(PASSES) for w in ((x * 16 & 0xFFFF) | (y * 16 & 0xFFFF) << 16, 128 // (i + 1))])
    for i, (slot, fn, mode, what) in enumerate(SCENES):
        at = TABLE + 0x100 + 16 * i
        out.append(f'# {what}')
        put(at, assemble(f'lui t9, {fn >> 16}\nori t9, t9, {fn & 0xFFFF}\nj {CAVE}\naddiu t8, zero, {mode}', at))
        out.append(f'1 {slot:x} 4 {at:08x} {fn:08x}')
    Path(sys.argv[1] if len(sys.argv) > 1 else ROOT / 'patches/widescreen/SLPS-25155.txt').write_text('\n'.join(out) + '\n', newline='\n')
if __name__ == '__main__': main()
