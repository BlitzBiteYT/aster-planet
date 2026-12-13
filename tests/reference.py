"""Freeze time, replay nine views after eviction, and save RGB PNGs + camera state."""
import ctypes as c
import hashlib
import json
import platform
import struct
import sys
import zlib
from pathlib import Path

from egl_context import Context, F


# Match the walks in landscape.py and the hover in presentation.py.
ROUTES = {
    "palm-strand": [{"action": 6}],
    "western-caldera": [{"action": 7}],
    "pine-valley": [{"action": 8}],
    "golden-savanna": [{"action": 9}],
    "red-mesa": [{"action": 10}],
    "glacier-lake": [{"action": 11}],
    "ember-basin": [{"action": 12}],
    "grove": [{"action": 6}, {"x": .31}, {"x": .58}, {"y": .75}],
    "lagoon-49m": [{"action": 6}, {"zoom": (2 / 49) ** .4114}],
}


def save_png(path, width, height, pixels):
    """Write a top-down RGB PNG from GL's bottom-up RGBA, using only stdlib."""
    def chunk(tag, data):
        return struct.pack(">I", len(data)) + tag + data + struct.pack(">I", zlib.crc32(tag + data))

    rows = bytearray()
    stride = 4 * width
    for start in reversed(range(0, height * stride, stride)):
        row = bytearray(pixels[start:start + stride])
        del row[3::4]
        rows.append(0)
        rows.extend(row)
    header = struct.pack(">2I5B", width, height, 8, 2, 0, 0, 0)
    path.write_bytes(b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", header)
                     + chunk(b"IDAT", zlib.compress(rows, 9)) + chunk(b"IEND", b""))


def state(ctx):
    values = (F * 8)()
    ctx.app.aster_capture_state.restype = c.c_uint32
    seed = ctx.app.aster_capture_state(values)
    yaw, pitch, heading, zoom, phase, wind, weather, seconds = values
    assert weather == 1 and wind == seconds == 0
    return seed, dict(yaw_rad=yaw, pitch_rad=pitch, heading_rad=heading, zoom=zoom,
                      clearance_m=ctx.app.Java_space_aster_Main_clearance(None, None),
                      solar_phase=phase, wind_clock=wind, weather="Clear", weather_s=seconds)


def capture(ctx, out):
    out.mkdir(parents=True, exist_ok=True)
    ctx.gl.glGetString.restype = c.c_char_p
    device = dict(architecture=platform.machine(), system=platform.system(),
                  renderer=ctx.gl.glGetString(0x1F01).decode(), gl=ctx.gl.glGetString(0x1F02).decode())
    manifest = dict(device=device, window_px=[ctx.width, ctx.height], frame_ms=0,
                    weather_action=21, scenes={})
    for quality in (100, 55):
        if quality == 55:
            ctx.reduce_quality()
        assert ctx.frame(action=21) == quality
        for visit in range(2):
            # The route ends next to the beach. Visit a distant stop even
            # between loops to evict the lagoon's cached cells before replay.
            ctx.frame(action=10)
            for name, route in ROUTES.items():
                for step in route:
                    assert ctx.frame(**step) == quality
                pixels = ctx.pixels()
                seed, pose = state(ctx)
                assert seed == manifest.setdefault("seed", seed)
                if name == "lagoon-49m":
                    assert pose["clearance_m"] == 49
                scene = manifest["scenes"].setdefault(name, dict(route=route, pose=pose, frames={}))
                assert pose == scene["pose"], (name, quality, pose)
                file = f"{name}-{quality}.png"
                digest = hashlib.sha256(pixels).hexdigest()
                if not visit:
                    save_png(out / file, ctx.width, ctx.height, pixels)
                    scene["frames"][quality] = dict(file=file, rgba_sha256=digest)
                else:
                    assert scene["frames"][quality]["rgba_sha256"] == digest, file
        print(f"{quality}% • {len(ROUTES)} deterministic views after revisiting")
    (out / "manifest.json").write_text(json.dumps(manifest, indent=2) + "\n")


if __name__ == "__main__":
    capture(Context(sys.argv[1]), Path(sys.argv[2]) if len(sys.argv) > 2 else Path("reference"))
