"""Exercise generation 2, including a version 1 visit at the same address."""
import ctypes as c
from pathlib import Path
import sys
import time
from egl_context import Context, F
from reference import save_png, state

ctx = Context(sys.argv[1])
out = Path("wildlands")
out.mkdir(exist_ok=True)
app = ctx.app
app.Java_space_aster_Main_seed.restype = c.c_uint32
app.Java_space_aster_Main_currentBody.restype = c.c_uint64

def call(name, *args):
    return getattr(app, "Java_space_aster_Main_" + name)(None, None, *args)

def visit(address, version=2):
    assert call("travel", *address, version) == 1
    start = time.monotonic()
    while True:
        result = call("advance")
        assert result > 0 and time.monotonic()-start < 60
        if result == 100:
            break
        time.sleep(.006)
    x, y, slot = address
    assert call("currentBody") == (x&0xffffff)<<32 | (y&0xffffff)<<8 | slot
    assert call("mode", 1) == 1
    ctx.frame(21)
    seed, _ = state(ctx)
    assert seed == call("seed", *address, version, 0)
    print(address, "version", version, "biome", call("seed", *address, version, 1) % (6 if version == 1 else 8))

def shot(label, zoom=512, heading=0):
    app.aster_probe(*map(F, [0, 0, heading, zoom, 0, 0]))
    ctx.frame()
    rgba = ctx.pixels()
    assert max(rgba[1::4]) > 100
    if label:
        save_png(out / (label+".png"), ctx.width, ctx.height, rgba)
    return rgba

call("configure", 3, 0, 0, 0, 0, 0, 0, 0, 0, 0)
first = (0, 0, 1)
visit(first)
landing = shot("first")
shot("edge", 512, 1.12)
shot("glade", 146)
overview = shot("shelf", 49)
visit(first, 1)
assert shot(None) != landing
visit((-13, 91, 2))
assert shot("second") != landing
shot("second-edge", 512, -1.1)
assert shot("second-high", 49) != overview
visit(first)
assert shot(None) == landing and shot(None, 49) == overview
print("Versioned travel, safe landings and exact forest replay passed")
if "--gallery" in sys.argv:
    climates = set()
    for i in [*range(1, 10), 24, 26]:
        climates.add(call("seed", i, 0, 2, 2, 1) % 8)
        visit((i, 0, 2))
        shot(str(i))
        shot(str(i)+"edge", 512, 1.25)
        shot(str(i)+"air", 135)
    assert climates == set(range(8))
    print("All eight landing climates accepted Walk")
