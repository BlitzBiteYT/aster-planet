"""Seeded off-tour visual survey. Pass an older output directory to compare."""
import ctypes as c
import json
import math
from pathlib import Path
import random
import sys
import time

from egl_context import Context, F
from reference import save_png

ctx = Context(sys.argv[1], 544, 250)
out = Path(sys.argv[2])
out.mkdir(exist_ok=True)
baseline = Path(sys.argv[3]) if len(sys.argv) > 3 else None
rng = random.Random(734)
manifest = []
ctx.app.Java_space_aster_Main_configure(None, None, 3, 0, 0, 0, 0, 0, 0, 0, 0, 1)
ctx.app.Java_space_aster_Main_currentBody.restype = c.c_uint64
# Ten worlds covering every arrival climate. The first camera tests the
# walkable landing. Random flight and orbital cameras stay above terrain.
for x in (1, 2, 4, 5, 6, 7, 8, 9, 24, 26):
    start = time.monotonic()
    assert ctx.app.Java_space_aster_Main_travel(None, None, x, 0, 2, 2) == 1
    while True:
        progress = ctx.app.Java_space_aster_Main_advance(None, None)
        assert progress > 0 and time.monotonic() - start < 60
        if progress == 100:
            break
        time.sleep(.005)
    assert ctx.app.Java_space_aster_Main_currentBody(None, None) == (x << 32) | 2
    print(x, "arrival ms", round(1000*(time.monotonic()-start)))
    assert ctx.app.Java_space_aster_Main_mode(None, None, 1) == 1
    for i, zoom in enumerate((512, 360, 250, 155, 110, 71, 49, 24, 7, 1)):
        extent = 0 if not i else 4900 if i < 7 else 130000
        pose = [rng.uniform(-extent, extent), rng.uniform(-extent, extent),
                rng.uniform(-math.pi, math.pi), zoom, 0, 0]
        ctx.app.aster_probe(*map(F, pose))
        action = (2, 3, 16, 2, 5)[i % 5]
        ctx.frame(action)
        rgba = ctx.pixels()
        if max(rgba[1::4]) <= 28 or len(set(rgba[1::4])) <= 10:
            print("Review low contrast", x, i, max(rgba[1::4]), len(set(rgba[1::4])))
        assert len(set(rgba[0::4])) + len(set(rgba[2::4])) > 4, (x,i)
        name = f"{x}-{i}"
        save_png(out / (name+".png"), ctx.width, ctx.height, rgba)
        row = dict(world=x, pose=pose, action=action, name=name)
        if baseline:
            old = (baseline / (name+".rgba")).read_bytes()
            assert len(old) == len(rgba)
            row["mean_rgb_delta"] = round(sum(abs(a-b) for k in range(3) for a,b in zip(old[k::4], rgba[k::4]))/(3*ctx.width*ctx.height), 3)
        else:
            (out / (name+".rgba")).write_bytes(rgba)
        manifest.append(row)
(out / "views.json").write_text(json.dumps(manifest, indent=2))
if baseline:
    print("Largest differences", sorted(((r["mean_rgb_delta"], r["name"]) for r in manifest), reverse=True)[:8])
print(len(manifest), "views")
