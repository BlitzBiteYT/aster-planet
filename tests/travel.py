"""Run the real GL travel path. No second context or app restart between planets."""
from pathlib import Path
import ctypes as c
import sys
import time
from egl_context import Context, F
from reference import save_png

ctx = Context(sys.argv[1])
app = ctx.app
out = Path("atlas")
out.mkdir(exist_ok=True)
app.Java_space_aster_Main_pose.restype = F
app.Java_space_aster_Main_chart.restype = c.c_uint64
app.Java_space_aster_Main_currentBody.restype = c.c_uint64


def call(name, *args):
    return getattr(app, "Java_space_aster_Main_" + name)(None, None, *args)


def pose():
    return [call("pose", i) for i in range(9)]


def restore(p):
    return call("restore", *map(F, p[:5]), int(p[5]), *map(F, p[6:]))


def change(body, old_view=None):
    assert call("travel", *body, 1) == 1
    start = time.monotonic()
    ticks = 0
    while time.monotonic()-start < 90:
        stage = call("advance")
        assert 0 < stage <= 100, stage
        if stage == 100:
            assert ticks >= 7
            x, y, slot = body
            assert call("currentBody") == ((x & 0xffffff) << 32 | (y & 0xffffff) << 8 | slot)
            print(body, "ready after", ticks, "upload steps")
            return
        if stage == 1:
            time.sleep(.012)
        else:
            ticks += 1
            if old_view and ticks in (1, 6, 12):
                ctx.frame()
                assert ctx.pixels() == old_view
    raise AssertionError("travel timeout")


def scene(name, action=6):
    ctx.frame(action)
    data = ctx.pixels()
    assert max(data[1::4]) > 105
    save_png(out / (name+".png"), ctx.width, ctx.height, data)
    return data


def maps(body):
    result = []
    for layer, offset in [("globe", 0), ("landing", 8192)]:
        # Read the exact RGB565 chart words used by Atlas.java, north up.
        data = bytearray()
        for row in reversed(range(128)):
            for col in range(64):
                word = call("chart", offset + row*64 + col)
                for shift in (0, 16, 32, 48):
                    v = word >> shift
                    data.extend(((v >> 8) & 248, (v >> 3) & 252, (v << 3) & 248, 255))
        assert len(set(data)) > 16
        save_png(out / f"{body}-{layer}.png", 256, 128, data)
        result.append(data)
    return result


home = (0, 0, 0)
other = (0, 0, 1)
ctx.frame(21)
beach = scene("home")
assert call("mode", 1) == 1
ctx.frame(y=1)
walk = pose()
assert walk[5] == 1 and walk[1] > 0
ctx.frame(zoom=.5)
assert call("mode", 3) == 0
assert call("mode", 2) == 1 and pose() == walk
assert restore([float("nan")] + walk[1:]) == -1 and pose() == walk
ctx.frame(6)
assert call("travel", *other, 7) == -1
assert call("travel", 4, -2, 3, 1) == 1
assert call("travel", *home, 1) == 0 and call("advance") == 0
ctx.frame()
assert ctx.pixels() == beach
chart = maps("home")
change(other, beach)
assert all(a != b for a,b in zip(chart, maps("other")))
landing = scene("other")
assert landing != beach and call("mode", 1) == 1
scene("other-orbit", 1)
assert call("travel", 1, 2, 1, 1) == 1
start = time.monotonic()
while call("advance") == 1:
    assert time.monotonic()-start < 90
    time.sleep(.01)
# Supersede a partially allocated texture set and evict the generated world.
change(home)
assert scene("home-again") == beach
assert maps("home-again") == chart
assert restore(walk) == 1 and pose() == walk
change(other)
assert scene("other-again") == landing
angles = [(3.14159,.01), (-3.14159,.01), (.2,1.57074), (-.4,-1.57074)]
def extremes():
    shots = []
    for lon, lat in angles:
        assert restore([lon,lat,.1,512,0,0,0,0,0]) == 0
        ctx.frame()
        shots.append(ctx.pixels())
        assert max(shots[-1][1::4]) > 80
    return shots

edges = extremes()
change((1, 0, 3))
scene("third")
change(other)
assert extremes() == edges
print("Safe return, cancellation, chart, world eviction, seam and pole replay passed")

# EGL may discard a backgrounded window during a partially uploaded trip.
# Recreate a portrait context with the same GL thread and resume the upload.
assert restore([0, 0, 0, 512, 0, 1, 0, 0, 0]) == 1
before = pose()
assert call("travel", *home, 1) == 1
start = time.monotonic()
while call("advance") == 1:
    assert time.monotonic()-start < 90
    time.sleep(.01)
assert 1 < call("advance") < 100
ctx = Context(sys.argv[1], 500, 1088)
ctx.frame()
assert call("currentBody") == 1 and pose() == before
assert max(ctx.pixels()[1::4]) > 105
for tick in range(100):
    stage = call("advance")
    assert stage > 0
    if stage == 100:
        break
assert stage == 100 and call("currentBody") == 0
assert restore(walk) == 1
ctx.frame()
assert pose() == walk and max(ctx.pixels()[1::4]) > 105
print("Portrait context recreation during a partial upload passed")
