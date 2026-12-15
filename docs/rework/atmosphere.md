# Aster · Atmosphere

These 1088 × 500 captures come from the release renderer on Mesa EGL. Select **Atlas → Worlds → Visit Aster**, then use **Atlas → Explore** to change the clock. Set **Sky** to **Clear** to match the gallery.

## Sunrise from orbit

![The illuminated rim and the day-night boundary above Aster](atmosphere/orbit-sunrise.png)

The rim follows the sun around the planet. As the camera descends, a thin layer of air over the map gives way to stronger haze along low, distant sightlines. The shaders approximate scattering with a height-dependent density and separate red, green and blue transmission.

## One view, four times of day

Choose **Landing** before setting the clock. Look across the bay to compare the morning light on the slopes with the sun reflected on the water at sunset.

| Sunrise | Day |
| --- | --- |
| ![Pink sky and lit slopes at sunrise](atmosphere/strand-sunrise.png) | ![Exposed rock layers above the turquoise shelf](atmosphere/strand-day.png) |
| **Sunset** | **Night** |
| ![Copper light reflected on the bay](atmosphere/strand-sunset.png) | ![Stars above the waterfalls](atmosphere/strand-night.png) |

The shoreline uses the same moving wave for foam and wet sand. The mineral layers, grains and shallow sandbars fade with pixel size. Turn inland to see gusts moving through grass and crowns. Storms increase the bend while plant roots and walking collisions stay fixed.

## Wildlands colors

| System (4, 0), slot 2 | System (6, 0), slot 2 |
| --- | --- |
| ![Golden forest under a violet sky](atmosphere/4.png) | ![Sunlit grass by the water](atmosphere/6.png) |
| **System (2, 0), slot 2** | **System (26, 0), slot 2** |
| ![Turquoise canopy above cool grass](atmosphere/2.png) | ![Dusty rose sky above ochre plains](atmosphere/26.png) |

The address and saved generator version determine the palette. Generator 2 varies foliage, sky and water, and warm mineral colors within the existing five families. Generator 1 keeps its family without those offsets. Aster keeps its original pigments. All worlds share the updated lighting. No save conversion is needed.

## Reproduce the captures

After the [release build](../../README.md#test-and-build-on-linux-x86-64), run these from the repository root.

```sh
(cd target && python3 ../tests/atmosphere.py release/libaster.so)
(cd target && python3 ../tests/wildlands.py release/libaster.so --gallery)
```

The first script writes to `target/atmosphere`. It compares repeated sunrises and isolates vegetation motion at a fixed solar phase. The second writes to `target/wildlands` and checks all eight arrival climates. On Android, compare the grove in Clear and Storm, check the clock buttons in portrait, and profile sustained frame times at the waterline and in dense woods.
