# Cinematic Worlds

## Three shots to try

1. **Golden hour.** Visit Aster, choose **Atlas → Explore → Landing** and set **Sky** to **Clouds**. Enter **Photo**, hold the scene and open **Lens, time & framing**. Set **Time** to 17:00 and **Grade** to **Cinematic**.
2. **Lightning on water.** At the same beach choose **Storm** and **Night**. Turn slightly right. The bolt lights the shore and reflects in the waves. Thunder arrives later. Turn **Lightning & thunder** off to keep the weather without electrical effects.
3. **A new horizon.** Design a Cold planet with Mountainous terrain and a 15-minute day. Use **Find a vista**, set the sky to Clear and watch the aurora after dark. **Save view** on the Map tab keeps the location.

<img src="cinematic/golden.png" width="49%" alt="Aster at 17:00 with a copper path of reflected light"> <img src="cinematic/strike.png" width="49%" alt="A night strike crossing the horizon above bright foam">

## The nine stages

1. **Lighting.** Sun angle drives the light on terrain, vegetation and water. Dawn has a pink cast and sunset turns copper. The renderer meters the scene, softens highlights and uses depth to block shafts of light behind trees and ridges.
2. **Planet design.** Choose the climate, terrain, vegetation, sea level, atmosphere, day length and weather. The design travels with the discovery. Temperature influences surface materials, wildlife, particles, weather and sound.
3. **Clouds and air.** Moving cloud layers share a weather front with ground shadows. The upper layers catch sunlight. Mist settles at low elevations. Air thickness affects distant terrain and the planet's rim in orbit.
4. **Storms.** Forked ground strikes and cloud-to-cloud flashes have weaker return strokes. The water and sky use the same bolt shape. A strike distance of 343–2,123 m sets the thunder delay at 343 m/s. Rain leaves wet highlights and ripples. Look away from the sun for a rainbow in **After rain**.
5. **Motion close to the camera.** Wind carries leaves, pollen, dust, snow and embers. Birds cross the landscape. Steep, wet cliffs have narrow cascades. Swells, glowing shorelines and underwater silhouettes add movement near the water.
6. **Night skies.** A planet's seed controls moons, rings, stars and nebulae. Look for moon phases, polar auroras, meteors, occasional showers, a solar transit and a reddish lunar shadow. The celestial events use timed visual effects.
7. **Camera and sound.** **Find a vista** scores up to 24 nearby positions and ten headings each for elevation, foreground clearance, water and skyline variation. **Cinematic flight** glides until touched. Settings include smooth or direct response, field of view, optional walk sway and music. The mix follows altitude, canopy and daylight, with footsteps for grass, snow, sand and rock.
8. **Photo tools.** Set the minute, sun direction, tilt, focus, framing and color. Use slow movement to line up the foreground. Capture a PNG at native resolution or use supersampling for smoother edges.
9. **Graphics scaling.** Light skips the gameplay effects pass. Balanced, High and Ultra use 6, 13 and 20 samples respectively for light shafts when the sun is in view. High and Ultra add local contact darkening and flare. Auto steps effects down under load or heat. Photo can temporarily use Ultra while cool.

<img src="cinematic/lookout.png" width="49%" alt="An automatic overlook above the palms at sunset"> <img src="cinematic/sandstorm.png" width="49%" alt="Sand blowing across the same coastline">

The renderer targets OpenGL ES 3.0. Cloud depth comes from slices through a moving texture. Shafts, contact shading and focus use the visible depth buffer. The lighting pass uses an RGBA8 scene, 16-bit depth and a glow buffer at one quarter of the window width and height. The full-screen triangle samples eight points for exposure. No image readback runs during normal play.

## Design a planet

Open **Atlas → Worlds → Design a planet** and tap each row to cycle choices. An empty seed picks a random address. Use the same numeric seed and settings to reproduce a design. A previously discovered address keeps its original design. Pick another seed to change it. **New planet** and **Surprise me** keep the quick random generator.

| Control | Choices |
| --- | --- |
| Temperature | Random, Frozen, Cold, Temperate, Warm, Hot, Extreme |
| Terrain | Random, Plains, Rolling, Mountainous |
| Vegetation | Native, Sparse, Normal, Dense |
| Ocean coverage | Natural, Low, Medium, High. These shift sea level. The actual coast depends on the terrain. |
| Atmosphere | Native, Thin, Normal, Thick |
| Day length | 6, 15, 30 or 60 minutes |
| Weather | Dynamic, Clear, Overcast, Stormy. Select **Auto** under **Sky** to follow the planet. |

The gallery shows six different addresses in temperature order. Each uses Mountainous terrain, Dense vegetation, Medium ocean coverage, Normal air and a 15-minute day. The native test sets a clear sky for the comparison.

| Frozen | Cold |
| --- | --- |
| ![Frozen valley](cinematic/frozen.png) | ![Conifers beneath a high pass](cinematic/cold.png) |
| **Temperate** | **Warm** |
| ![Grass and a broken skyline](cinematic/temperate.png) | ![Green hills and dense woodland](cinematic/warm.png) |
| **Hot** | **Extreme** |
| ![Desert coast below red rock](cinematic/hot.png) | ![Ash plain and lava under a ringed planet](cinematic/extreme.png) |

<img src="cinematic/temperate-night.png" width="49%" alt="The temperate field at night under stars and a moon"> <img src="cinematic/extreme-night.png" width="49%" alt="The same lava plain glowing at night">

### Save compatibility

The journal still writes format 2 and reads formats 1 and 2. Existing generator 1 and 2 addresses keep their terrain rules. Older clients cannot load a journal containing a designed planet. Keep a backup before switching back to an earlier build.

The recipe version starts with `0x30000`. The low three bits store temperature 1–6. Six two-bit fields starting at bits 3, 5, 7, 9, 11 and 13 store terrain, vegetation, ocean, atmosphere, day length and weather in menu order. The seed resolves Random temperature before saving. Geometry uses the design tag without the options as its random seed input, so a weather or clock change cannot scramble the elevation field. Stream 5 sets the palette, 6 identifies the planetary system and 7 supplies sky variation.

## Frame and save

In **Atlas → Explore → Photo**, hold to open the tools and choose **Lens, time & framing**. Dragging **Time** freezes the clock. **Resume time** starts it again. Angle the sun up to 180° either way, tilt by ±35°, choose a 20–100° field of view or focus up to 300 m away. Exposure starts on Auto. Use warmth and bloom with Natural, Cinematic, Dreamy, Dramatic or Vintage grading.

Choose Native, 16:9, 21:9 or Square. Tap **Done**, hold again and choose a PNG option. The file contains the crop without preview bars. Both 2× and experimental 3× increase the internal width and height, then downsample. The 10.4 million internal pixel cap allows 3× at 1280×720 and 2× at 1920×1080. Heat, power saving, texture limits or allocation failure can force native rendering. Tap once in the scene to exit. The chosen time stays and the previous sky and gameplay lens return.

## Verification

The Linux host passed 40 Rust unit tests, 10 contract tests, four Java programs and all 17 EGL scripts. The Android build passed ARMv7 and ARM64 library checks, alignment, signature, audio packaging and launcher checks. The 800×400 images in this document come from the game renderer. Run the [build and test commands](../../README.md#test-and-build-on-linux-x86-64) to reproduce them in `target/cinematic`. The test visits addresses (1–6, 0) in slot 2 and checks both native and reduced rendering.

### Host frame times

The table reports median / 95th percentile frame times in milliseconds. Lower is faster. These runs used a four-CPU Linux host with Mesa software rendering at 1088×500. Each scene had four warmup frames and 45 measured frames with a simulated 17 ms input step. The harness waits for GL to finish. The 55% run uses a fixed resolution and reduced weather, shadow and reflection settings. The change in that column includes both resolution and detail.

| Scene | Founder & Crew at 100% | Cinematic at 100% | Cinematic at 55% |
| --- | ---: | ---: | ---: |
| Orbit | 6.8 / 20.1 | 6.7 / 20.8 | 3.8 / 6.6 |
| Descent | 44.9 / 74.0 | 48.9 / 86.1 | 26.8 / 49.1 |
| Beach | 28.0 / 40.9 | 32.4 / 56.4 | 18.5 / 25.9 |
| Grove | 38.3 / 63.6 | 40.5 / 55.0 | 21.8 / 28.2 |
| Lagoon | 39.7 / 61.5 | 37.8 / 56.5 | 20.8 / 32.4 |
| River | 37.3 / 48.7 | 40.0 / 70.5 | 20.6 / 27.8 |
| Storm | 29.8 / 38.7 | 50.3 / 107.2 | 18.9 / 25.5 |
| Sunset | 29.5 / 45.2 | 37.6 / 78.2 | 19.9 / 27.2 |
| Night | 27.7 / 39.9 | 35.9 / 50.6 | 20.1 / 27.8 |

Storms had the largest increase. The full-resolution storm median grew from 29.8 to 50.3 ms. Sunset and night also cost more. Reduced detail brought the storm median down to 18.9 ms. Short runs can vary with CPU scheduling, shader compilation and terrain uploads. Measure sustained performance on the target phones before drawing conclusions about Android frame rates.

To repeat, build `5c905fa` in a separate checkout, copy its host library to `target/crew-base.so` here and build this branch in release mode. From `target` run each command separately.

```sh
python3 ../tests/profile_frames.py ./crew-base.so --frames 45
python3 ../tests/profile_frames.py release/libaster.so --frames 45
python3 ../tests/profile_frames.py release/libaster.so --low --frames 45
```

### Remaining device checks

- On ARMv7 and ARM64, follow the [performance field checks](performance.md). Fly through a storm at sunset for ten minutes, then switch from Auto to Light. Watch for frame spikes, heat, black borders and glare across occluded sunlight.
- In portrait and landscape, design a planet, save a view, visit a settlement and relaunch. Check the old discovery and its crew as well as the new climate.
- In Photo, save each frame shape through the Android file picker. Compare output bounds to the preview. Check both an eligible 3× capture and a fallback.
- Listen for thunder after the visible flash, test the electrical effects switch and change walking materials. Check interruptions and music recovery after an audio focus change.
