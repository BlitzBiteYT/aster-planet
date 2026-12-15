"""Exercise motion pressure, cooling, photo snapshots and restoration on GLES3."""
import sys
from egl_context import Context

ctx = Context(sys.argv[1], 640, 320)
app = ctx.app

def photo(flags):
    app.Java_space_aster_Main_photoMode(None, None, flags)

def pace(heat, slow):
    app.Java_space_aster_Main_pacing(None, None, heat, slow)

def configure(scale):
    app.Java_space_aster_Main_configure(None, None, 0, 0, scale, 0, 0, 0, 0, 0, 0, 1)

# Micro-frames avoid timing this test on the host CPU.
configure(0)
for _ in range(24):
    q = ctx.frame(x=.08, ms=32, small=True)
assert q < 100
for _ in range(65):
    q = ctx.frame(ms=16.67, small=True)
assert q == 100
pace(25, 1)
assert ctx.frame(ms=33.33, small=True) == 85
pace(0, 0)
configure(2)
assert ctx.frame(6) == 70
base = ctx.pixels()
photo(2)
assert ctx.frame(ms=33) == 70
frozen = ctx.pixels()
assert ctx.frame(ms=33) == 70 and ctx.pixels() == frozen
assert ctx.frame(16) == 70 and ctx.pixels() != frozen
ctx.frame(2)
photo(2 | 4)
assert ctx.frame() == 100
native = ctx.pixels()
photo(2 | 8)
assert ctx.frame() == 200
aa = ctx.pixels()
assert aa != native and sum(abs(a-b) for a,b in zip(aa[1::4],native[1::4])) < 14*ctx.width*ctx.height
assert ctx.frame() == 200 and ctx.pixels() == aa
pace(25, 1)
assert ctx.frame() == 100
pace(0, 0)
photo(0)
assert ctx.frame() == 70 and ctx.pixels() == base
print("Motion pressure, pacing, manual scale, photo freeze, 2x resolve, heat fallback and restoration passed")
app.Java_space_aster_Main_upscale(None, None, 1)
assert ctx.frame() == 70
filtered = ctx.pixels()
assert base != filtered
for scale, expected in [(1,55),(3,85),(4,100),(2,70)]:
    configure(scale)
    assert ctx.frame() == expected
    pixels = ctx.pixels()
    for x in [0,ctx.width-1]:
        for y in [0,ctx.height-1]:
            i = (y*ctx.width+x)*4
            assert max(pixels[i:i+3]) > 15
assert pixels == filtered
app.Java_space_aster_Main_upscale(None, None, 0)
assert ctx.frame() == 70 and ctx.pixels() == base
print("Edge-aware upscale, scale transitions, borders and linear fallback passed")
