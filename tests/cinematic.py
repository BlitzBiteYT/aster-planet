"""Exercise the Android bridges and save repeatable frames from the actual renderer."""
import ctypes as c
from pathlib import Path
import sys
import time
from egl_context import Context, F
from reference import save_png

ctx = Context(sys.argv[1], 800, 400)
out = Path("cinematic")
out.mkdir(exist_ok=True)
app = ctx.app
app.Java_space_aster_Main_pose.restype = F
app.Java_space_aster_Main_acoustics.restype = c.c_uint64

def call(method, *args):
    return getattr(app, "Java_space_aster_Main_" + method)(None, None, *args)

def lens(fov=0, sun=0, tilt=0, exposure=0, warmth=0, bloom=100, focus=0, grade=0, aspect=0, flags=0):
    call("lens", fov, sun, tilt, exposure, warmth, bloom, focus, grade, aspect, flags)

def shot(name="", action=0, scale=100):
    assert ctx.frame(action) == scale
    pixels = ctx.pixels()
    assert max(pixels[1::4]) > 45
    if name:
        save_png(out / (name+".png"), ctx.width, ctx.height, pixels)
    return pixels

def travel(x, recipe):
    assert call("travel", x, 0, 2, recipe) == 1
    start = time.monotonic()
    while True:
        status = call("advance")
        assert status > 0 and time.monotonic()-start < 60
        if status == 100:
            break
        time.sleep(.004)

assert call("travel", 2, 0, 2, 0x30007) < 0
ctx.frame(6)
ctx.frame(22)
call("photoMode", 2)
lens(grade=1)
call("clock", 1020)
assert abs(call("pose", 4)-.208333) < .0001
sunset = shot("golden")
assert ctx.frame(ms=35) == 100 and ctx.pixels() == sunset
for args in (dict(sun=70), dict(fov=31), dict(tilt=17), dict(exposure=54),
             dict(warmth=-90), dict(focus=3), dict(bloom=0)):
    lens(grade=1, **args)
    assert shot() != sunset, args
lens(aspect=3)
square = shot()
assert max(square[:3]) < 16 and max(square[1600:1603]) > 16
lens()
call("photoMode", 18)
shot("triple", scale=300)
call("pacing", 25, 1)
shot(scale=100)
call("pacing", 0, 0)
call("photoMode", 0)
ctx.frame(6)
for i, name in enumerate(["snow","blizzard","sandstorm","ash","after-rain","drizzle"],7):
    shot(name,20+i)
    assert (call("acoustics") >> 32) & 255 == i
ctx.frame(24)
app.aster_probe(*map(F, [0,0,.46,512,0,1.32]))
shot("strike",5)
ctx.frame(21)
ctx.frame(6)
call("vista")
assert 1 < call("pose",3) < 512
shot("lookout",3)
lens(flags=4)
start = (call("pose",0),call("pose",1))
for _ in range(6):
    ctx.frame(ms=30)
assert start != (call("pose",0),call("pose",1))
lens()
print("Photo controls, time, crop, weather, supersampling, thermal limit and automatic flight passed")

seen = set()
for i, name in enumerate(["frozen","cold","temperate","warm","hot","extreme"],1):
    recipe = 0x30000 | i | 3<<3 | 3<<5 | 2<<7 | 2<<9 | 1<<11
    travel(i, recipe)
    assert (call("acoustics") >> 48) & 255 == i
    ctx.frame(21)
    ctx.frame(6)
    assert call("mode",1)==1
    call("mode",0)
    still = shot(name,2)
    seen.add(still)
    ctx.frame(4)
    shot(name+"-night",5)
    assert shot(action=2) == still
    call("vista")
    shot(name+"-vista",3)
    ctx.frame(1)
    shot(name+"-orbit")
    call("configure",1,0,1,0,0,0,0,0,1,4)
    shot(action=6,scale=55)
    call("configure",0,0,0,0,0,0,0,0,0,1)
    print(name, "passed")
assert len(seen)==6
