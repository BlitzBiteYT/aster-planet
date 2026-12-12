"""Optional asset rebuild. Input is the 1K JPEG data from the listed CC0 assets.
Install etcpak==0.9.15 and ImageMagick, run from the project root with the source directory.
"""
from pathlib import Path
import subprocess, sys, etcpak

sources = dict(meadow="rocky_terrain_02", scree="rocky_trail_02",
               granite="rock_face_03", snow="snow_02", moss="aerial_rocks_02")
for material, source in sources.items():
    for channel, suffix in [("color", "Diffuse"), ("normal", "nor_gl")]:
        jpg = Path(sys.argv[1]) / f"{source}_{suffix}.jpg"
        with Path(f"assets/{material}_{channel}.etc2").open("wb") as out:
            for level in range(11):
                side = 1024 >> level
                pixels = subprocess.check_output(["convert", str(jpg), "-resize",
                    f"{side}x{side}!", "-depth", "8", "rgba:-"])
                # Even the last two mip levels occupy one ETC2 block.
                out.write(etcpak.compress_etc2_rgb(pixels * max(1, 16 // (side*side)),
                                                   max(4,side), max(4,side)))
