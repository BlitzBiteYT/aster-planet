"""Character acceptance route. Uses the shipped JNI actions in a real EGL context."""
from pathlib import Path
import sys
from egl_context import Context,F
from reference import save_png

ctx = Context(sys.argv[1], 900, 600)
ctx.app.Java_space_aster_Main_pose.restype = F
folder = Path("crew")
folder.mkdir(exist_ok=True)


def call(name, *args):
    return getattr(ctx.app, "Java_space_aster_Main_" + name)(None, None, *args)


def play(op, a=0, b=0):
    return call("play", op, a, b)


def q(field):
    return play(0, field)


def checkpoint():
    return [play(31, i) for i in range(play(30))]


def restore(words):
    assert play(32) == 0
    for word in words:
        assert play(33, word) == 0
    assert play(34) == 0


def location():
    return [call("pose", i) for i in range(4)]


def wait(count, step=80):
    for _ in range(count):
        ctx.frame(ms=step, small=True)


def shot(name, **motion):
    ctx.frame(**motion)
    pixels = ctx.pixels()
    assert max(pixels[1::4]) > 120
    save_png(folder / (name + ".png"), ctx.width, ctx.height, pixels)
    return pixels


def frozen():
    call("photoMode", 2)
    ctx.frame(ms=17)
    before = ctx.pixels()
    ctx.frame(ms=90)
    assert ctx.pixels() == before
    call("photoMode", 0)


call("configure", 3, 0, 0, 0, 0, 0, 0, 0, 0, 0)
ctx.frame(6)
ctx.frame(21)
assert play(1) == 0 and q(2) == 1
wait(1)
cargo = checkpoint()
here = location()
assert play(29) == 0
front = shot("founder")
back = shot("pack", x=1.14)
assert front != back and q(50) == 1
assert here == location() and cargo == checkpoint()
frozen()
assert play(3, 1000, 0) == 0
wait(8, 40)
assert q(50) == 0 and location() != here
walk = shot("walk")
assert play(25) == 0
wait(6, 40)
assert shot("sprint") != walk
assert play(4) == 0
wait(8, 40)
assert q(39) > 80
shot("jump")
play(3)
wait(24, 40)
assert q(39) == 0
play(25)
play(21)
wait(10, 50)
assert play(2) == 0 and q(2) == 0
# The previous save format contains only the user's perspective preference.
first = checkpoint()
assert first[0] == 1
assert play(2) == 0
restore(first)
assert q(2) == 0 and q(50) == 0 and checkpoint() == first
assert play(6, 2) == 0 and q(19) == 1
wait(6)
shot("scanner")
assert play(26) == 0
play(3, 0, 1000)
wait(max(1, int((q(20)-2)/.304)))
play(3)
assert play(5) == 41
wait(5)
shot("gather")
restore(cargo)
play(21)
wait(2)
# A water landing exercises both floating and full swim cycles.
ctx.app.aster_probe(*map(F, [0, 50, 0, 512, 0, 1]))
wait(18)
assert q(17) == 1
idle = shot("float")
play(3, 0, 1000)
wait(13)
assert shot("swim") != idle
frozen()
play(3)
restore(cargo)
play(21)
for kind in [0, 2, 3, 1]:
    assert play(10, kind) == 0 and q(14) == 0 and play(15) == 0
assert play(36, 2) == 29
for i in range(3):
    assert play(18) == 0 and play(19, i, 1) == 0
wait(44)
here = location()
before = checkpoint()
subjects = []
for i, name in enumerate(["builder", "grower", "hauler"]):
    assert play(36, i) == 0
    subjects.append(shot(name))
    assert q(51) == i and q(50) == 1 and location() == here
    frozen()
assert checkpoint() == before and len(set(subjects)) == 3
wait(30)
assert play(36, 1) == 0
assert shot("basket") != subjects[1]
wait(60)
assert play(36, 2) == 0
assert shot("crate") != subjects[2]
assert play(19, 2, -1) == 0
wait(1)
assert q(50) == 0 and q(51) == -1
assert play(19, 2, 1) == 0
for tier in (1, 3):
    call("configure", tier, 0, 0, 0, 0, 0, 0, 0, 0, 0)
    shot("village-"+str(tier))
print("Founder rig, two perspectives, inspection, freeze, swimming, crew jobs and detail tiers passed")
