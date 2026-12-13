"""Verify the two opening storyboard shots and save native frames at both tiers."""
from pathlib import Path
from statistics import median
import sys

from egl_context import Context
from reference import save_png
from projection import turn_pixel

ctx = Context(sys.argv[1])
w, h = ctx.width, ctx.height
out = Path("bay")
out.mkdir(exist_ok=True)


def at(frame, x, y, channel):
    # Coordinates in the saved, top-down image.
    return frame[4 * ((h - 1 - y) * w + x) + channel]


def shot(name, action, quality):
    assert ctx.frame(action) == quality
    pixels = ctx.pixels()
    save_png(out / f"{name}-{quality}.png", w, h, pixels)
    return pixels


def islands(day, sunset, night, turned):
    # Project the silhouettes and the open sky around them into a second
    # heading. A screen-space decoration cannot follow the same rays.
    yaw = .22
    for x, top, bottom in [(385, 45, 133), (679, 25, 153), (934, 95, 184)]:
        count = matches = 0
        for i in range(x - 32, x + 32):
            for j in range(top, bottom + 28):
                u, v = turn_pixel(i, h-1-j, yaw, w, h)
                xx, yy = int(u), h-1-int(v)
                rock = at(day, i, j, 2) < 174
                count += rock
                matches += rock == (at(turned, xx, yy, 2) < 174)
        assert count > 2400 and matches > .958 * 64 * (bottom + 28 - top), (x, count, matches)
        # The cyan water and the gaps around it stay clear of the dark keel.
        assert all(at(day, i, j, 2) > 174 for i in range(x-5, x+6)
                   for j in range(bottom+3, bottom+26))
        # Compare the body and neighboring sky at the same height.
        for image, channel, sign in [(day, 2, -1), (sunset, 0, -1), (night, 2, 1)]:
            y = (top + bottom) // 2
            contrast = median(at(image, i, y, channel) - at(image, i+108, y, channel)
                              for i in range(x-6, x+7))
            assert sign * contrast > 7, (x, channel, contrast)


def coast(quality):
    ctx.frame(1)
    previous = 1
    distances = []
    for zoom in (6, 7, 8, 10, 12, 12.01, 13, 14, 16, 18):
        assert ctx.frame(zoom=zoom/previous) == quality
        frame = ctx.pixels()
        # Track the green shore beyond blue water in the center of the bay.
        edge = median(next(j for j in range(8, 100)
                           if at(frame, x, h//2-j, 1) > at(frame, x, h//2-j, 2))
                      for x in range(528, 560))
        distances.append(edge)
        previous = zoom
    assert abs(distances[5] - distances[4]) <= 1
    assert all(-1 <= b - a <= 8 for a, b in zip(distances, distances[1:]))
    assert distances[-1] > 2.5 * distances[0]
    return distances


for q in (100, 55):
    if q == 55:
        ctx.reduce_quality()
    ctx.frame(20)  # Auto, at t=0 just like the opening frame
    ctx.frame(1)
    phases = [("noon", 2), ("sunset", 3), ("night", 5)]
    orbit = [shot("orbit-" + name, action, q) for name, action in phases]
    # Sample the landing region itself. A full-frame mean mostly measures space.
    light = [sum(at(frame, x, y, 1) for x in range(w//2-24, w//2+24)
                 for y in range(h//2-24, h//2+24)) / (48*48) for frame in orbit]
    assert light[0] > light[1] + 20 and light[1] > light[2] + 15, light
    ctx.frame(6)
    day, sunset, night = [shot("strand-" + name, action, q) for name, action in phases]
    ctx.frame(6)
    ctx.frame(x=-.22/3.5)
    islands(day, sunset, night, ctx.pixels())
    ctx.frame(21)  # Clear for coastline measurements
    print(f"{q}% • orbit, three suspended silhouettes, shore offsets", coast(q))
