"""Render the clock presets and isolate the wind clock from camera and sun."""
from pathlib import Path
import sys

from egl_context import Context, F
from reference import save_png, state


ctx = Context(sys.argv[1])
out = Path("atmosphere")
out.mkdir(exist_ok=True)
ctx.frame(21)  # clear, fixed clock


def shot(action, label=None):
    assert ctx.frame(action) == 100
    frame = ctx.pixels()
    if label:
        save_png(out / (label + ".png"), ctx.width, ctx.height, frame)
    return frame


def probe(x, z, heading, zoom, seconds=0):
    ctx.app.aster_probe(*map(F, [x, z, heading, zoom, 0, seconds]))


def clock_cycle(label):
    dawn = shot(16, label + "-sunrise")
    _, pose = state(ctx)
    assert abs(pose["solar_phase"] - .785) < .0001
    day = shot(2, label + "-day")
    sunset = shot(3, label + "-sunset")
    night = shot(5, label + "-night")
    assert sum(day[1::4]) > sum(dawn[1::4]) > sum(night[1::4])
    assert sum(abs(a-b) for a, b in zip(dawn[::4], sunset[::4])) > 8*ctx.width*ctx.height
    assert shot(16) == dawn and state(ctx)[1] == pose


ctx.frame(1)
clock_cycle("orbit")
ctx.frame(6)
clock_cycle("strand")
probe(0, 0, -2.43, 512)
shot(16, "first-light")
ctx.frame(6)
ctx.frame(x=.31)
ctx.frame(x=.58)
ctx.frame(y=.75)
_, grove = state(ctx)


def breeze(seconds):
    probe(grove["yaw_rad"]*100000, grove["pitch_rad"]*100000,
          grove["heading_rad"], grove["zoom"], seconds)
    return shot(2)


still = breeze(0)
gust = breeze(.65)
assert breeze(500) == still
# Read bottom-up. The foreground holds grass and the upper region has crowns.
for lo, hi in [(0, 85), (310, 500)]:
    region = slice(4*ctx.width*lo+1, 4*ctx.width*hi, 4)
    moved = sum(abs(a-b) > 20 for a, b in zip(still[region], gust[region]))
    print("Changed green samples", lo, hi, moved)
    assert moved > 500
print("Orbit and ground sunrise, clock replay and vegetation motion passed")
