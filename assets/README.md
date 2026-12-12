# Terrain scans

All five source materials are [Poly Haven CC0 assets](https://polyhaven.com/license). The 0.4 and 0.5 apps bundled ETC2 RGB8 mip chains derived from their 1K diffuse and OpenGL normal JPEGs.

| Layer | Original | Contributors |
|---|---|---|
| meadow | [Rocky Terrain 02](https://polyhaven.com/a/rocky_terrain_02) | Amal Kumar |
| scree | [Rocky Trail 02](https://polyhaven.com/a/rocky_trail_02) | Amal Kumar |
| granite | [Rock Face 03](https://polyhaven.com/a/rock_face_03) | Dario Barresi, Rico Cilliers |
| snow | [Snow 02](https://polyhaven.com/a/snow_02) | Rob Tuytel |
| moss | [Aerial Rocks 02](https://polyhaven.com/a/aerial_rocks_02) | Rob Tuytel |

The checked-in files are ready to use. To repack, name each downloaded file with its asset ID followed by `_Diffuse.jpg` or `_nor_gl.jpg` and run `python tools/pack.py /path/to/sources` with ImageMagick and etcpak 0.9.15 installed.
