"""Writes patches/widescreen/SLPS-25529.txt (Rebirth): the 16:9 camera, and a small routine that keeps 2D parts in their 4:3 shape.

The game queues its drawing by depth, in a table of lists (341EDC). Everything that is 2D is at depth 2064 and up; the effects of a
fight are below. The routine sits in memory the game does not use. The function that runs a scene (menu, selection, fight ...) for one
frame is the last thing that queues anything; in the scene's virtual table it is replaced by an entry that calls the real one, then goes
over those lists and moves every x to 3/4 of its distance from the middle of the screen. Each part is marked with the number of the
frame, so a scene inside a scene does not move it twice."""
import sys
from pathlib import Path
from make_widescreen import assemble, PASSES
ROOT = Path(__file__).parent.parent
CAVE = 0xF0000
# virtual table slot, the function the game has there, what becomes of a picture as large as the screen, which scene
# (left as wide as the screen; squeezed, with its own edge mirrored at the sides; squeezed, with its last column drawn out to the side)
WIDE, WINGS, EDGE, SELECT = 1, 2, 3, 4   # SELECT: as WIDE, and the two fighters go to the sides
SCENES = [
    (0x357D70, 0x219170, WINGS, 'CMtitle: main menu'),
    (0x357DA0, 0x21B240, WINGS, 'COption'),
    (0x357E30, 0x225FB0, SELECT, 'CSelect'),
    (0x357CC8, 0x20A018, WIDE, 'CGameCtlCTask: runs the other modes; list and title of the episodes'),
    (0x306DF4, 0x1BC378, WINGS, 'a scene made of functions, not a class: the videos of the story, one picture as large as the screen'),
    (0x357C80, 0x1FF188, WIDE, 'CGame: fights, episodes'),
    (0x357C50, 0x1FC550, WIDE, 'CHiddenElement: something new has appeared'),
    (0x357D40, 0x2187B0, EDGE, 'CLogo'),
    (0x357DD0, 0x21DF80, WINGS, 'COpening: the opening film'),
    (0x358140, 0x245738, EDGE, 'CWarning'),
]
TABLE = CAVE + 0xA00
def routine(queue, lists, new, first, frame, left, table=TABLE, fighter=0x1000):
    """queue: loads the address the game's drawing queue hangs on; lists, new: offsets from it of the table of lists and of the place for
    the next packet; first: first 2D depth (the last one is 15 on); frame: offset from gp of the number of the frame; left: x of the
    left side of the screen (the middle is 0x8000); table: where the data is; fighter: width of a fighter in SELECT"""
    x = lambda far: 0x8000 + round(far * (0x8000 - left))   # -1 to 1
    wing = left - 0x7000 and 0x500 or 0x4C0
    return f"""
common:
    addiu sp, sp, -96
    sd    ra, 0(sp)
    sd    s0, 8(sp)
    sd    s1, 16(sp)
    sd    s2, 24(sp)
    sd    s3, 32(sp)
    sd    s4, 40(sp)
    jalr  t9
    sw    t8, 48(sp)
    {queue('t7')}
    lw    s1, {lists}(t7)    # lists by depth: 16 bytes each, two lists of first and last packet
    ori   t0, zero, {first * 16}  # the 2D depths
    addu  s1, s1, t0
    addiu s2, s1, 0x100
    lw    s3, {frame}(gp)    # number of the frame
    lui   t0, 0x5A00
    addu  s3, s3, t0
    ori   t5, zero, 0x8000  # the middle of the screen, 2048.0
    ori   t6, zero, {x(-1)}  # left side
    ori   t7, zero, {x(1)}  # right side
list:
    lw    s0, 0(s1)
    lw    s4, 4(s1)
packet:
    beq   s0, s4, nextlist
    lw    t0, 0(s0)         # DMA tag: how it goes on
    srl   t1, t0, 28
    andi  t1, t1, 7
    addiu t2, zero, 2       # next: at the address in the tag
    beq   t1, t2, follow
    addiu t2, zero, 1       # cnt: right behind it. The episodes upload pictures with these
    beq   t1, t2, behind
    addiu t2, zero, 3       # ref: data elsewhere, goes on behind the tag
    bne   t1, t2, nextlist
    nop
    beq   zero, zero, look
    addiu s0, s0, 16
behind:
    sll   t0, t0, 16
    srl   t0, t0, 12
    addu  s0, s0, t0
    beq   zero, zero, look
    addiu s0, s0, 16
follow:
    lw    s0, 4(s0)
look:
    beq   s0, zero, nextlist
    lw    t0, 0(s0)
    srl   t1, t0, 28
    andi  t1, t1, 7
    addiu t2, zero, 2
    bne   t1, t2, packet
    sll   t0, t0, 16
    srl   t0, t0, 18
    beq   t0, zero, packet  # shorter than any part
    lw    t0, 8(s0)         # a word of the DMA tag nobody reads
    beq   t0, s3, packet
    sw    s3, 8(s0)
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
    beq   t1, t0, strip
    addiu t0, zero, 0x29    # area with a colour per corner: 10 registers, 4 corners 16 bytes apart
    beq   t1, t0, area
    addiu t2, s0, 0x30
    addiu t0, zero, 0x19    # area in one colour: 6 registers, 4 corners 8 bytes apart
    bne   t1, t0, packet
    addiu t3, zero, 8
area:
    lhu   t0, 0(t2)         # a corner at a side of the screen stays there
    beq   t0, t6, stays
    nop
    beq   t0, t7, stays
    subu  t0, t0, t5
    sll   t8, t0, 1
    addu  t0, t0, t8
    sra   t0, t0, 2
    addu  t0, t0, t5
    sh    t0, 0(t2)
stays:
    addiu t4, t4, -1
    bne   t4, zero, area
    addu  t2, t2, t3
    beq   zero, zero, packet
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
    beq   zero, zero, packet
    nop
nextlist:
    addiu s1, s1, 8
    bne   s1, s2, list
    nop
    ld    s4, 40(sp)
    ld    s3, 32(sp)
    ld    s2, 24(sp)
    ld    s1, 16(sp)
    ld    s0, 8(sp)
    ld    ra, 0(sp)
    jr    ra
    addiu sp, sp, 96
# An upright strip can be a picture, a fighter or a bar as well: corners at 40, 50, 60, 70, their texture places 8 bytes before.
strip:
    lhu   a1, 0x40(s0)
    lhu   a2, 0x70(s0)
    lhu   t0, 0x60(s0)
    bne   a1, t0, corner
    lhu   t0, 0x50(s0)
    bne   a2, t0, corner
    lhu   t0, 0x42(s0)
    lhu   t1, 0x72(s0)
    subu  t0, t1, t0
    srl   t0, t0, 11
    beq   t0, zero, stripbar
    lw    t1, 48(sp)
    subu  t0, a2, a1
    addiu t8, zero, {x(1) - x(-1)}
    beq   t0, t8, packet    # as wide as the screen: stays, also while it moves sideways
    addiu t8, zero, {SELECT}
    bne   t1, t8, corner
    addiu t8, zero, {fighter}
    bne   t0, t8, corner
    addu  t0, a1, a2
    srl   t0, t0, 16        # 1: right half
    addiu t1, zero, {(0x8000 - left) // 2}
    mult  t0, t0, t1
    addiu t1, t0, {(left - 0x8000) // 4}
fighter:
    lhu   t0, 0(t2)
    subu  t0, t0, t5
    sll   t8, t0, 1
    addu  t0, t0, t8
    sra   t0, t0, 2
    addu  t0, t0, t5
    addu  t0, t0, t1
    sh    t0, 0(t2)
    addiu t4, t4, -1
    bne   t4, zero, fighter
    addu  t2, t2, t3
    beq   zero, zero, packet
    nop
stripbar:
    addu  a3, s0, zero
    addu  t2, a1, zero
    lhu   a1, 0x38(a3)
    jal   stripedge
    lhu   t1, 0x48(a3)
    addu  t2, a2, zero
    lhu   a1, 0x48(a3)
    jal   stripedge
    lhu   t1, 0x38(a3)
    addiu t2, a3, 0x40
    beq   zero, zero, corner
    addiu t4, zero, 4
sprite:
    addiu t3, zero, 0x10
    lhu   a1, 0x40(s0)
    subu  a1, a1, t6        # 0 at the left side
    lhu   a2, 0x50(s0)
    subu  a2, a2, t7        # 0 at the right side
    sw    a1, 52(sp)
    bne   a1, zero, oneside
    sw    a2, 56(sp)
    bne   a2, zero, bar
    lhu   t0, 0x42(s0)
    lhu   t1, 0x52(s0)
    subu  t0, t1, t0
    srl   t0, t0, 11
    beq   t0, zero, bar     # less than 128 lines high
    lw    t0, 48(sp)
    addiu t1, zero, {WIDE}
    beq   t0, t1, packet    # stays as wide as the screen
    addiu t1, zero, {SELECT}
    beq   t0, t1, packet
    addiu t1, zero, {EDGE}
    beq   t0, t1, bar
    addu  a3, s0, zero
    lhu   a1, 0x38(s0)
    addiu a1, a1, 0x240     # 36 pixels in, so that no pass leaves the picture
    addiu a2, a1, {wing}
    ori   t8, zero, {x(-1)}
    jal   wing
    ori   t9, zero, {x(-.75) + 0x18}
    lhu   a1, 0x48(a3)
    addiu a1, a1, -0x240
    addiu a2, a1, {-wing}
    ori   t8, zero, {x(1)}
    jal   wing
    ori   t9, zero, {x(.75) - 0x18}
    addiu t2, a3, 0x40
    beq   zero, zero, corner
    addiu t4, zero, 2
oneside:
    bne   a2, zero, corner
    addiu t4, zero, 2
# A bar that reaches a side: its last column is drawn out to that side.
bar:
    addu  a3, s0, zero
    lw    t0, 52(sp)
    bne   t0, zero, barright
    ori   t8, zero, {x(-1)}
    lhu   a1, 0x38(s0)
    lhu   t1, 0x48(s0)
    jal   edge
    ori   t9, zero, {x(-.75)}
barright:
    lw    t0, 56(sp)
    bne   t0, zero, bardone
    ori   t8, zero, {x(.75)}
    lhu   a1, 0x48(a3)
    lhu   t1, 0x38(a3)
    jal   edge
    ori   t9, zero, {x(1)}
bardone:
    addiu t2, a3, 0x40
    beq   zero, zero, corner
    addiu t4, zero, 2
# A copy of the sprite a3 from x t8 to t9 with one column of its texture (a1), queued behind s0.
edge:
    sltu  t1, a1, t1        # a1: U at the side, t1: at the other end; one column in, whichever way round the picture is
    sll   t0, t1, 5
    sll   t1, t1, 3
    addu  t0, t0, t1
    addu  a1, a1, t0
    addiu a1, a1, -0x18
    {queue('t2')}
    lw    t0, {new}(t2)
    addiu t1, t0, 0x60
    sw    t1, {new}(t2)
    addu  t2, a3, zero
    addu  t4, t0, zero
copy:
    ld    a2, 0(t2)
    sd    a2, 0(t4)
    addiu t4, t4, 8
    bne   t4, t1, copy
    addiu t2, t2, 8
    sh    t8, 0x40(t0)
    sh    t9, 0x50(t0)
    sh    a1, 0x38(t0)
    sh    a1, 0x48(t0)
    beq   zero, zero, queue
    addu  a0, t0, zero
# The same for a strip, which can be drawn from right to left. t2: x of this end; nothing happens when it is not at a side.
stripedge:
    ori   t8, zero, {x(-1)}
    beq   t2, t6, atside
    ori   t9, zero, {x(-.75)}
    ori   t8, zero, {x(.75)}
    bne   t2, t7, inside
    ori   t9, zero, {x(1)}
atside:
    sltu  t1, a1, t1
    sll   t0, t1, 5
    sll   t1, t1, 3
    addu  t0, t0, t1
    addu  a1, a1, t0
    addiu a1, a1, -0x18
    {queue('t2')}
    lw    t0, {new}(t2)
    addiu t1, t0, 0x80
    sw    t1, {new}(t2)
    addu  t2, a3, zero
    addu  t4, t0, zero
copystrip:
    ld    a0, 0(t2)
    sd    a0, 0(t4)
    addiu t4, t4, 8
    bne   t4, t1, copystrip
    addiu t2, t2, 8
    sh    t8, 0x40(t0)
    sh    t9, 0x50(t0)
    sh    t8, 0x60(t0)
    sh    t9, 0x70(t0)
    sh    a1, 0x38(t0)
    sh    a1, 0x48(t0)
    sh    a1, 0x58(t0)
    sh    a1, 0x68(t0)
    beq   zero, zero, queue
    addu  a0, t0, zero
# Puts the packets t0 to a0 behind s0 and goes on from a0.
queue:
    lw    t1, 4(s0)
    sw    t1, 4(a0)
    bne   s0, s4, queued
    sw    t0, 4(s0)
    addu  s4, a0, zero
    sw    a0, 4(s1)
queued:
    jr    ra
    addu  s0, a0, zero
inside:
    jr    ra
    nop
# The side of a large picture (a3): its own edge mirrored, laid over itself a little apart, dark outwards.
# a1, a2: U at the picture and at the side of the screen; t9, t8: the same for X
wing:
    sd    v0, 64(sp)
    sd    v1, 72(sp)
    {queue('t7')}
    lw    t3, {new}(t7)
    addu  v1, t3, zero
    lui   t4, {table >> 16}
    ori   t4, t4, {table & 0xFFFF}
    addiu t2, zero, {len(PASSES)}
pass:
    addu  a0, t3, zero
    addiu t3, a0, 0x90
    addiu t2, t2, -1
    lui   t0, 0x2000        # DMA tag: 8, next
    ori   t0, t0, 8
    sw    t0, 0(a0)
    sw    t3, 4(a0)
    sw    s3, 8(a0)
    sw    zero, 12(a0)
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
    ld    t0, 0x20(a3)
    addiu t0, t0, 6         # from sprite to shaded strip
    sd    t0, 0x20(a0)
    ld    t0, 0x28(a3)
    sd    t0, 0x28(a0)
    lw    t0, 0x30(a3)      # colours: half at the picture, an eighth at the side; opacity 1, 1/2, 1/3 ... for an even mix
    srl   t1, t0, 24
    lw    v0, 4(t4)
    mult  t1, t1, v0
    srl   t1, t1, 7
    sll   t1, t1, 24
    srl   v0, t0, 1
    lui   t7, 0x7F
    ori   t7, t7, 0x7F7F
    and   v0, v0, t7
    or    v0, v0, t1
    srl   t0, t0, 3
    lui   t7, 0x1F
    ori   t7, t7, 0x1F1F
    and   t0, t0, t7
    or    t0, t0, t1
    sw    t0, 0x30(a0)
    sw    v0, 0x48(a0)
    sw    t0, 0x60(a0)
    sw    v0, 0x78(a0)
    lh    t1, 0(t4)         # texture: moved a little in each pass
    addu  t0, a2, t1
    sh    t0, 0x38(a0)
    sh    t0, 0x68(a0)
    addu  t0, a1, t1
    sh    t0, 0x50(a0)
    sh    t0, 0x80(a0)
    lh    t1, 2(t4)
    lhu   t0, 0x3A(a3)
    addiu t0, t0, 0x180
    addu  t0, t0, t1
    sh    t0, 0x3A(a0)
    sh    t0, 0x52(a0)
    lhu   t0, 0x4A(a3)
    addiu t0, t0, -0x180
    addu  t0, t0, t1
    sh    t0, 0x6A(a0)
    sh    t0, 0x82(a0)
    sh    t8, 0x40(a0)
    sh    t9, 0x58(a0)
    sh    t8, 0x70(a0)
    sh    t9, 0x88(a0)
    lhu   t0, 0x42(a3)
    sh    t0, 0x42(a0)
    sh    t0, 0x5A(a0)
    lhu   t0, 0x52(a3)
    sh    t0, 0x72(a0)
    sh    t0, 0x8A(a0)
    lw    t0, 0x34(a3)      # Q
    lw    t1, 0x44(a3)      # Z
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
    bne   t2, zero, pass
    addiu t4, t4, 8
    {queue('t7')}
    sw    t3, {new}(t7)
    addu  t0, v1, zero
    ld    v0, 64(sp)
    ld    v1, 72(sp)
    ori   t7, zero, {x(1)}
    beq   zero, zero, queue
    addiu t3, zero, 0x10
"""
CODE = routine(lambda r: f'lui   {r}, 0x34', 0x1EDC, 0x1ED4, 2064, -0x1F0, 0x7000)
def main():
    out = ["""# Ultraman Fighting Evolution Rebirth (SLPS-25529): true 16:9, for --widescreen-patches. Written by scripts/make_widescreen_rebirth.py.
# place address bytes 16:9 4:3
# The camera's horizontal scale (0.857, times 3/4), read by everything that draws or leaves out 3D parts.
1 330fc4 4 3f248b44 3f5b645a
# The camera's matrix has focal length x scale in it, and the game only works it out again when the camera changes.
product 330ed0 330fc0 330fc4
# The 2D parts keep their 4:3 shape. The routine is there in both modes: the switch can fall in the middle of it."""]
    entries = TABLE + 0x100
    put = lambda at, words: out.extend(f'1 {at + 4 * i:x} 4 {w:08x} {w:08x}' for i, w in enumerate(words))
    code = assemble(CODE, CAVE)
    assert len(code) * 4 <= TABLE - CAVE, len(code) * 4
    put(CAVE, code)
    put(TABLE, [w for i, (x, y) in enumerate(PASSES) for w in ((x * 16 & 0xFFFF) | (y * 16 & 0xFFFF) << 16, 128 // (i + 1))])
    for i, (slot, fn, mode, what) in enumerate(SCENES):
        at = entries + 16 * i
        out.append(f'# {what}')
        put(at, assemble(f'lui t9, {fn >> 16}\nori t9, t9, {fn & 0xFFFF}\nj {CAVE}\naddiu t8, zero, {mode}', at))
        out.append(f'1 {slot:x} 4 {at:08x} {fn:08x}')
    Path(sys.argv[1] if len(sys.argv) > 1 else ROOT / 'patches/widescreen/SLPS-25529.txt').write_text('\n'.join(out) + '\n', newline='\n')
if __name__ == '__main__': main()
