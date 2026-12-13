"""Exercise the settings JNI contract without recreating the GL context."""
import ctypes as c
import sys
from pathlib import Path

from egl_context import Context, F
from reference import save_png

ctx = Context(sys.argv[1])
app = ctx.app
app.Java_space_aster_Main_soundscape.restype = c.c_uint64


def configure(preset=3, distance=0, scale=0, models=0, mirror=0, shadows=0,
              clouds=0, slow=0, quiet=0, sky=1):
    app.Java_space_aster_Main_configure(None, None, preset, distance, scale,
                                       models, mirror, shadows, clouds, slow, quiet, sky)


def capture(action=0, expected=100):
    actual = ctx.frame(action)
    assert actual == expected, (action, actual, expected)
    pixels = ctx.pixels()
    for i in (0, ctx.width - 1, ctx.width * (ctx.height - 1), ctx.width * ctx.height - 1):
        assert max(pixels[4*i:4*i+3]) > 15, (i, actual)
    return pixels


def changed(a, b):
    return sum(x != y for x, y in zip(a[1::4], b[1::4]))


for preset, scale in enumerate((100, 65, 85, 100, 100)):
    configure(preset)
    capture(6, scale)

# Return to a fixed pose after rebuilding both the stream and the instance buffers.
configure(distance=1, models=3)
near = capture(8)
configure(distance=4, models=3)
wide = capture()
configure(distance=4, models=1)
simple = capture()
assert changed(near, wide) > 250
assert changed(wide, simple) > 5000
configure(distance=1, models=3)
assert capture() == near
out = Path("settings")
out.mkdir(exist_ok=True)
for label, pixels in [("near-detailed", near), ("wide-detailed", wide), ("wide-simple", simple)]:
    save_png(out / f"pine-{label}.png", ctx.width, ctx.height, pixels)
print("Five presets, independent tree range and model LOD, stable roots")

configure()
ctx.frame(6)
ctx.frame(zoom=(2/49)**.4114)
assert app.Java_space_aster_Main_clearance(None, None) == 49
full = capture()
for i, scale in enumerate((55, 70, 85, 100), 1):
    for reflection in (1, 2, 3):
        configure(preset=1, scale=i, mirror=reflection, shadows=2, clouds=2)
        frame = capture(expected=scale)
        if reflection == 1:
            dry = frame
        else:
            assert changed(dry, frame) > 100
configure()
assert capture() == full
print("Mirror transitions at 49 m fill the window at all resolutions")


# Test the cloud and terrain shadow switches independently of the preset.
configure(shadows=1, clouds=2, sky=2)
contact = capture(6)
configure(shadows=2, clouds=2, sky=2)
shadowed = capture()
configure(shadows=2, clouds=1, sky=2)
thin = capture()
assert changed(contact, shadowed) > 100
assert changed(shadowed, thin) > 100
configure(shadows=2, clouds=2, sky=2)
assert capture() == shadowed
print("Cloud and shadow switches preserve the camera and clock")


def storm(quiet):
    configure(quiet=quiet, sky=4)
    app.aster_probe(F(0), F(0), F(0), F(512), F(0), F(1.31))
    flash = capture()
    gains = app.Java_space_aster_Main_soundscape(None, None).to_bytes(8, 'little')
    assert gains[0] > 150 and gains[4] == 255
    app.aster_probe(F(0), F(0), F(0), F(512), F(0), F(2.29))
    ctx.frame(ms=25)
    assert app.Java_space_aster_Main_thunder(None, None) == 1-quiet
    return flash


ctx.frame(6)
assert changed(storm(0), storm(1)) > ctx.width * ctx.height // 2
print("Lightning and thunder toggle independently of rain and surf")
