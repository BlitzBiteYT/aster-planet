"""Trace the actual water, both above the lagoon and on the regional map."""
import sys
from pathlib import Path
from statistics import mean

from egl_context import Context, F
from projection import turn_pixel
from reference import save_png

ctx = Context(sys.argv[1])
w, h = ctx.width, ctx.height
out = Path("river")
out.mkdir(exist_ok=True)


def shot(name, action=0, zoom=1):
    assert ctx.frame(action, zoom=zoom) == quality
    data = ctx.pixels()
    save_png(out / f"{name}-{quality}.png", w, h, data)
    return data


def rgb(frame, x, y):
    i = 4*(y*w+x)
    return frame[i:i+3]


def cyan(frame, x, y):
    r, g, b = rgb(frame, x, y)
    return b > 162 and g > 151 and min(g,b) > r+31


def falls(first, rotated):
    # Scan above the far shore in bottom-up pixels. These corridors cross rock,
    # not sky. Verify water at the same world-space bearings after rotation.
    for x in [368, 738, 985]:
        source = visible = 0
        for y in range(205, 263):
            points = [i for i in range(x-14, x+15) if cyan(first, i, y)]
            source += bool(points)
            for i in points:
                u, v = turn_pixel(i, y, .22, w, h)
                if any(cyan(rotated, int(u)+dx, int(v)) for dx in (-1, 0, 1)):
                    visible += 1
                    break
        assert min(source, visible) >= 49, (x, source, visible)


def free(depth):
    ctx.app.aster_probe(F(0), F(45), F(0), F(512), F(depth), F(0))
    pixels = shot(f"immersion-{depth}")
    return mean(pixels[1::4])


for quality in (100, 55):
    if quality == 55:
        ctx.reduce_quality()
    ctx.frame(21)
    first = shot("springs", 6)
    ctx.frame(x=-.22/3.5)
    falls(first, ctx.pixels())
    for action, name in [(13, "estuary"), (14, "lake"), (15, "valley")]:
        frame = shot(name, action)
        aquatic = sum(cyan(frame, x, y) for y in range(0,h,3) for x in range(0,w,3))
        assert aquatic > 500, (name, aquatic)
        ctx.frame(1)
        assert ctx.frame(action) == quality and ctx.pixels() == frame
    # The northern valley must remain readable from the 12x nadir view.
    ctx.frame(1)
    atlas = shot("map", zoom=12)
    scale = .413*h*12/100000
    for east, north in [(900,1490), (850,1700), (940,1950), (820,2200), (660,2500)]:
        u, v = int(w/2+east*scale), int(h/2+north*scale)
        contrast = max(rgb(atlas,x,y)[2] - rgb(atlas,x,y)[0]
                       for x in range(u-1,u+2) for y in range(v-1,v+2))
        assert contrast > 10, (u,v,contrast)
    ctx.frame(8)
    ctx.frame(1)
    ctx.frame(zoom=12)
    assert ctx.pixels() == atlas
    assert free(2) > free(15) + 10
    ctx.frame(6)
    clear = shot("clear", 13)
    fog = shot("mist", 25)
    assert mean(abs(a-b) for a,b in zip(clear[1::4],fog[1::4])) > 6
    ctx.frame(26)
    assert not ctx.app.Java_space_aster_Main_thunder(None,None)
    print(f"{quality}% • spring alignment, river return, orbit, depth fade and fog")
