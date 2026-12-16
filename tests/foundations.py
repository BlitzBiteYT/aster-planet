"""Exercise the same JNI commands used by the expedition HUD on real terrain."""
import ctypes as c
from pathlib import Path
import sys
import time
from egl_context import Context, F
from reference import save_png

ctx = Context(sys.argv[1])
ctx.app.Java_space_aster_Main_pose.restype = F
folder = Path("foundations")
folder.mkdir(exist_ok=True)


def call(name, *args):
    return getattr(ctx.app, "Java_space_aster_Main_"+name)(None, None, *args)


def play(op, a=0, b=0):
    return call("play", op, a, b)


def q(field, i=0):
    return play(0, field, i)


def dump():
    return [play(31, i) for i in range(play(30))]


def load(words):
    assert play(32) == 0
    for w in words:
        assert play(33, w) == 0
    return play(34)


def visit(x, y, slot, version):
    assert call("travel", x, y, slot, version) == 1
    start = time.monotonic()
    while True:
        state = call("advance")
        assert 0 < state <= 100 and time.monotonic()-start < 60
        if state == 100:
            break
        time.sleep(.008)
    assert dump() == [] and q(0) == 0


def shot(name):
    ctx.frame()
    pixels = ctx.pixels()
    assert max(pixels[1::4]) > 100
    save_png(folder / (name+".png"), ctx.width, ctx.height, pixels)


def wait(frames):
    for _ in range(frames):
        ctx.frame(ms=100, small=True)


def build(kind):
    assert play(10, kind) == 0
    assert q(14) == 0, (kind, q(14))
    assert play(15) == 0


call("configure", 3, 0, 0, 0, 0, 0, 0, 0, 0, 0)
ctx.frame(6)
assert play(1, 1) == 0 and q(0) and call("mode", 3) == 1
assert play(10, 1) == 5 and play(18) == 16
assert q(2) == 1 and play(2) == 0 and q(2) == 0
assert play(2) == 0 and q(2) == 1
assert q(38) == 5
assert play(6, 6) == 0 and q(19) == 11
assert play(27) == 0 and q(19) < 0
assert play(10, 0) == 0 and q(14) == 0
before = dump()
assert play(11, 0, -10000) == 0 and q(14) != 0
assert play(15) != 0 and dump() == before
assert play(16) == 0 and dump() == before
assert play(10, 0) == 0
assert play(13) == 0 and q(15) == 0
assert play(11, 1573, 0) == 0 and q(40) % 100 != 0
rotation = q(47)
assert 0 <= rotation < 4
for turn in range(1, 5):
    assert play(12) == 0 and q(47) == (rotation + turn) % 4
assert play(14, 1) == 0 and q(16) == 1
assert play(13) == 0 and play(16) == 0
assert play(10, 0) == 0
shot("01-blueprint")
assert play(15) == 0 and q(12) == 1
assert play(17) == 0 and dump() == before
build(0)
assert play(10, 0) == 4
assert play(10, 1) == 0
assert play(11, 0, 0) == 0 and q(14) == 13
assert play(15) == 13 and q(12) == 1
assert play(16) == 0
build(2)
build(3)
build(1)
assert q(11) == 2 and q(10) == 5
for _ in range(5):
    assert play(18) == 0
assert play(18) == 16 and q(8) == q(9) == 5
for job in [0, 1, 1, 2, 3]:
    assert play(19, job, 1) == 0
assert q(9) == 0 and play(19, 1, 1) == 23
assert play(17) == 16
wait(34)
assert q(27, 0) == 100
shot("02-village")
food, wood = q(22, 2), q(22, 0)
wait(90)
assert q(22, 2) > food and q(22, 0) > wood
assert play(20, 0) == 0 and q(24, 0) == 2
assert play(22, 2) == 0 and play(7, 0) == 0
assert play(7, 0) == 2 and q(7) == 1
assert play(8) == 0 and play(4) == 0
wait(3)
assert q(39) > 80 and q(4) < 100
wait(10)
assert q(39) == 0 and play(9) == 0
assert play(6, 2) == 0 and q(19) == 1
assert play(26) == 0
if q(20) > 4:
    play(3, 0, 1000)
    wait(max(1, int((q(20)-2)/.38)))
    play(3)
assert play(5) == 41 and q(46) == 1
assert play(21) == 0
wait(20)
assert play(24) == 0 and call("pose", 3) == 1
shot("03-orbit")
saved = dump()
assert load(saved[:-1]) == -1 and dump() == saved
assert load([2]+saved[1:]) == -1 and dump() == saved
assert call("travel", 1, 3, 1, 2) == 1
assert call("travel", 0, 0, 0, 1) == 0 and dump() == saved
visit(0, 0, 1, 2)
assert play(1, 2) == 0 and q(12) == 0 and q(46) == 0
build(0)
assert q(38) >= 4
wait(35)
shot("04-new-world")
other = dump()
visit(0, 0, 0, 1)
assert load(saved) == 0 and dump() == saved
assert play(21) == 0 and q(8) == 5 and q(46) == 1
shot("05-return")
visit(0, 0, 1, 2)
assert load(other) == 0 and dump() == other and q(12) == 1
if "--gallery" in sys.argv:
    for i in [*range(1, 10), 24, 26]:
        visit(i, 0, 2, 2)
        assert play(1, i % 3) == 0
        assert q(38) >= 4, (i, q(38))
        build(0)
        assert q(2) == 1
        wait(34)
        shot(f"landing-{i}")
print("Survey, plot rejection, construction, five workers, harvest, upgrades, travel and restoration passed")
