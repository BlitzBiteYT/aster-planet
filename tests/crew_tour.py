"""Record the 24-second character reel. Pipe stdout to FFmpeg as bottom-up RGBA."""
import ctypes as c
import math
from pathlib import Path
import struct
import sys
from egl_context import Context, F
from reference import save_png

ctx = Context(sys.argv[1], 1280, 720)
app = ctx.app
app.Java_space_aster_Main_soundscape.restype = c.c_uint64


def call(name, *args):
    return getattr(app, "Java_space_aster_Main_"+name)(None, None, *args)


def play(op, a=0, b=0):
    assert call("play", op, a, b) == 0, (op, a, b)


def save():
    count = call("play", 30, 0, 0)
    return [call("play", 31, i, 0) for i in range(count)]


def restore(data, ticks=0):
    play(32)
    for word in data:
        play(33, word)
    play(34)
    for _ in range(ticks):
        ctx.frame(ms=100, small=True)


def scene(name, seconds, pan=0, cue=lambda i: None):
    print(name, file=sys.stderr, flush=True)
    n = seconds*24
    for i in range(n):
        cue(i)
        t = i/(n-1)
        d = 0 if i == 0 else (math.cos(math.pi*(i-1)/(n-1))-math.cos(math.pi*t))/2
        ctx.frame(x=pan*d/3.5, ms=1000/24)
        pixels = ctx.pixels()
        if i in (2, n//4, n//2, n-3):
            save_png(Path(f"{name}-{i:02d}.png"), ctx.width, ctx.height, pixels)
        sys.stdout.buffer.write(pixels)
        audio.write(struct.pack("<Q", call("soundscape")))


def run(i):
    if i == 0:
        play(3, 800, 0)
    if i == 34:
        play(25)
        play(3, 1000, 0)
    if i == 50:
        play(4)
    if i == 86:
        play(3)


with open("crew-audio.bin", "wb") as audio:
    call("configure", 3, 0, 0, 0, 0, 0, 0, 0, 0, 0)
    ctx.frame(6)
    ctx.frame(21)
    play(1)
    landing = save()
    play(29)
    scene("founder", 4, 3.89)
    play(29)
    scene("stride", 4, cue=run)
    # Use the host-only camera probe to skip the trip to open water.
    app.aster_probe(*map(F, [0, 50, 0, 512, 0, 1]))
    for _ in range(10):
        ctx.frame(ms=90, small=True)
    play(3, 520, 820)
    scene("swim", 2, -0.28)
    play(3)
    restore(landing)
    play(21)
    for kind in [0, 2, 3, 1]:
        play(10, kind)
        play(15)
    for i in range(3):
        play(18)
        play(19, i, 1)
    for _ in range(34):
        ctx.frame(ms=100, small=True)
    settlement = save()
    play(36, 0)
    scene("builder", 4, -0.48)
    restore(settlement, 31)
    play(36, 1)
    scene("grower", 4, 0.64)
    restore(settlement, 80)
    play(36, 2)
    scene("hauler", 4, 0.54)
    play(29)
    scene("home", 2, -0.23)
