# Aster · Waterfalls and wildlife

Explore a procedural planet from orbit to the water's edge. Aster runs offline on Android 6+ (ARMv7 or ARM64) using Rust and OpenGL ES 3.0. This branch includes rework stages 2 and 3.

![Three hanging springs over the Palm Strand lagoon](docs/rework/stage-3/palm-strand-100.png)

**[Download Stage 3 APKs](https://github.com/BlitzBiteYT/aster-planet/releases/tag/v0.9.0-rework.3)** · [20-second gameplay preview](https://github.com/BlitzBiteYT/aster-planet/raw/a04b4e80819c5467a5b0f670481ca2cf6808ba97/Aster-Stage-3.mp4)

**[Explore the new gallery](docs/rework/stage-3/README.md)** · [Build the current source](#test-and-build-on-linux-x86-64) · [Previous public build and install notes, Stage 1](https://github.com/BlitzBiteYT/aster-planet/releases/tag/v0.9.0-rework.1)

Open **Settings** at the top left and scroll to **Explore the river**. Start at **River mouth** and follow the white water uphill to **Spring lake**. **Valley from above** shows the route back to the lagoon. These shortcuts move the camera on one continuous planet. The orange roofs and flags mark the bends. They are scenery. Construction and walking with collisions are planned for later stages.

<img src="docs/rework/stage-3/estuary-100.png" width="49%" alt="River mouth and a lodge on the bank"> <img src="docs/rework/stage-3/valley-100.png" width="49%" alt="River draining from the mountain">

[Rework plan](rework.md) · [Roadmap](ROADMAP.md) · [Contributor handoff](AGENTS.md) · [Engine history](PLAN.md)

## Graphics settings

Choose **Auto**, **Light**, **Balanced**, **High** or **Ultra**. Auto starts at High and adjusts to frame times. Ultra starts at native resolution with the widest range. To see the new geometry up close on a slower device, keep **Plants & rocks** on **Detailed** and try a shorter **Loading distance** or a lower **Resolution**.

| Loading distance | Trees and wildlife groups | Stones | Close grass | Tall tufts |
| --- | ---: | ---: | ---: | ---: |
| Near | 160 m | 30 m | 7 m | 20 m |
| Medium | 255 m | 40 m | 10 m | 27 m |
| Far | 360 m | 48 m | 13 m | 34 m |
| Wide | 640 m | 82 m | 18 m | 51 m |

Distances are outer limits. Trees simplify with distance and ground cover fades with altitude. Terrain, the river and major landmarks remain visible beyond those limits. Override resolution (55%, 70%, 85% or native), model detail, reflections, shadows and weather detail independently. Select **Preset** on any row to follow quality again. The frame limit targets 30 or 60 fps. Settings persist between sessions. **Restore defaults** resets all choices, including sound.

## Weather and sound

Tap **Sky** at the top right to cycle through Auto, Clear, Clouds, Rain, Storm, Fog and Calm. Auto moves a front through the bay every 90 seconds. Calm follows the same front without lightning or thunder. To keep the storm and remove flashes and thunder, turn **Lightning & thunder** off. Switching tour stops resets the clock and preserves the weather mode.

Listen for surf at the strand, rushing water near the channel, birds in the trees and chimes near lodges and ice. Turn to hear water move across the stereo field. **Ambience** controls the landscape. **Weather** controls rain and thunder. Both follow the Android media volume.

<img src="docs/cloudy.png" width="49%" alt="Moving clouds over Palm Strand"> <img src="docs/rain.png" width="49%" alt="Rain crossing the bay">

<img src="docs/bolt.png" width="49%" alt="Lightning over the lagoon"> <img src="docs/fog.png" width="49%" alt="Fog veiling the foothills">

The sky, cloud shadows and overhead map sample a moving seeded cloud texture. The cloud deck and screen-space rain are visual approximations. Fog thickens with distance and settles in low areas. Rain and lightning fade out between 380 and 1,280 m clearance. Light weather detail skips the second cloud layer and moving cloud shadows and reduces rain from 1,152 to 512 streaks. The weather images above are from 0.9.

## Exploring the planet

| Gesture | Effect |
| --- | --- |
| Hold one finger still | Visit the next stop on the seven-stop tour. After an orbital reset, hold to return to Palm Strand. |
| Tap once on the surface | Step through daylight, sunset, twilight and night. The six-minute clock keeps running. |
| Double tap | Return to orbit and reset the clock. |
| Pinch or spread | Ascend or descend between orbit and 2 m above the surface. |
| Drag | Rotate the planet in orbit. Near the ground, drag horizontally to turn and vertically to move. |
| Tap with two fingers | Show or hide altitude, FPS and internal resolution. |

### Wild Worlds tour

Hold one finger still, then lift and hold again to advance. Each stop is a location on the same planet. You can leave the route at any time by walking or flying.

| Stop | What to look for |
| --- | --- |
| Palm Strand | Gliding rays between the hanging springs |
| Western Caldera | Drifting ribs of rock above the lakes |
| Pine Valley | Lantern moths and a mossy arch |
| Golden Savanna | Long-legged grazers passing a wind harp |
| Red Mesa | Floating sandstone shards and a flock circling the towers |
| Glacier Lake | Ice shelves, a warm spring and northern lights after dark |
| Ember Basin | Cinders rising through obsidian petals |

<img src="docs/rework/stage-3/pine-valley-100.png" width="49%" alt="Pine Valley"> <img src="docs/rework/stage-3/golden-savanna-100.png" width="49%" alt="Grazers in Golden Savanna">

<img src="docs/rework/stage-3/red-mesa-100.png" width="49%" alt="Red Mesa"> <img src="docs/rework/stage-3/glacier-lake-100.png" width="49%" alt="Glacier Lake">

![Ember Basin at sunset](docs/rework/stage-3/ember-basin-100.png)

### Inland grove

Turn around at the beach and drag vertically to walk inland. The tufts thin out near the tide line. Trees and boulders stay in the same places when you turn or return.

![Sunlit trees, rocks and two layers of grass behind the beach](docs/rework/stage-3/grove-100.png)

### Earlier views from 0.9 · Western caldera

The same viewpoint at sunset, twilight and night. The sun moves more slowly near the horizon.

![Sunset over the twin lakes](docs/lookout.png)

<img src="docs/afterglow.png" width="49%" alt="Twilight in the caldera"> <img src="docs/stars.png" width="49%" alt="Stars over the mountain pass">

### Earlier views from 0.9 · From the strand to the sky

<img src="docs/sunset.png" width="49%" alt="Late sun reflected at the shoreline"> <img src="docs/lagoon.png" width="49%" alt="Above the lagoon">

![Looking down on the starter islands](docs/aerial.png)

All frames come from the native shaders on Mesa at 1088 × 500. The Android gesture hint fades after launch.

## Rendering

Rust owns generation, camera motion, the solar clock, geometry and rendering. The Android activity forwards gestures and manages the GL surface. Everything runs offline. Change seed 734 in build.rs to regenerate the planet. The opening region uses designed landmark positions, with procedural warping, ridgelines and shorelines.

- **Orbit** shades the globe and amber satellite with triangular facets. The globe uses a 2048 × 1024 global atlas, elevation and moisture data and a 512 × 512 ridge tile. The same 1024 × 1024 local elevation and slope field supplies the archipelago to the orbit and ground shaders. From 6× to 8× the regional map blends into a scale-matched overhead terrain mesh. Perspective and tilt follow after 12×. Android applies pinch changes in log space to smooth large input steps.
- **Terrain** uses nested world-space grids. The center spans 76 × 76 cells at about 4.88 m spacing. Outer rings double the spacing and join their parents along the boundary. Camera turns leave the underlying vertices in place. The reflection uses the same technique with 48 × 48 cells per level.
- **Color** comes from a shared shader palette for sand, grass, rock and snow. Triangle normals on cliffs blend back into broad slope normals with distance. Warm sun, blue skylight and moonlight give the mountains depth. The old [photo materials](assets/README.md) remain in the source archive for prior versions and are excluded from the app.
- **Water** combines a mirrored terrain draw, distorted reflections, sky light, glints, shallow color and a thin foam band. Reflections fade out between 115 and 240 m clearance. The sea is a flat surface with animated shading. The distant ocean, terrain shadows and atmosphere are approximations.
- **Climate** combines latitude, altitude and moisture with a 256 × 256 field of local temperature, aridity and geothermal activity. Designed landmarks in the starting islands showcase the biomes. Ice and lava use stylized shading on the sea-level plane.
- **Streaming** groups terrain samples and plant and rock placements into chunks of 16 × 16 cells per layer. A worker prepares an extra ring. The render thread fills missing visible chunks on jumps and evicts distant data. The base terrain stays available through the baked atlases and nested grids. An unchanged camera reuses instance buffers while the light and wind move.
- **Waterways** use a regional drainage solve with a fixed lake spill level. The ground, orbital map, roots and audio sample the same 151 cross-sections. Waterfalls have separate meshes and impact foam. Reflections can be disabled, rendered at half size for terrain, or include the hanging islands and falls. Underwater rendering is a host test only.
- **Surface detail** uses instanced trees, cacti, rocks and grass. Close models have folded leaves, tiered crowns and irregular stone faces. Trees switch to five-triangle silhouettes at 80–110 m. Nine groups of wildlife and effects use fixed home cells and seeded loops. Distant flocks use three silhouettes. The landmarks and wildlife share a draw.
- **Performance** uses a base limit of 850,000 pixels for Auto through High. Light and Balanced use 65% and 85% of the capped dimensions. Auto evaluates 90 frames at a time against the selected 16.67 or 33.33 ms target. Manual settings take precedence. Ultra or a manual native resolution can exceed the base cap.
- **Presentation** keeps the Android window size stable during quality changes. Full quality renders directly. Lower settings use a reusable color and depth buffer followed by a linear blit to the entire window. This avoids a frame with a smaller viewport and black borders while Android resizes the surface.

The camera follows sampled terrain without a collision controller. Tree silhouettes can change visibly on approach. Surface objects stop beyond about 63° latitude, where the local projection stretches, and distant reflections can diverge from their silhouettes. The regional map and globe now follow the selected solar phase. The amber satellite is decorative. Mirrors omit foliage, wildlife and lodges. The floating islands have no collision. The FPS readout measures draw callbacks. A physical device is needed for frame pacing and sustained performance measurements.

## Test and build on Linux x86-64

Use Rust 1.88, Mesa EGL and GLES development libraries, Python 3, zip, unzip, a JDK with keytool, Android SDK platform 35, Build Tools 35.0.0 and NDK r27c. The build also supports ECJ 3.38.0 via the optional ECJ environment variable pointing to its jar.

```bash
rustup target add aarch64-linux-android armv7-linux-androideabi
export BT="$ANDROID_HOME/build-tools/35.0.0"
export ANDROID_JAR="$ANDROID_HOME/platforms/android-35/android.jar"
export NDK="$ANDROID_HOME/ndk/27.2.12479018"
export CARGO_TARGET_DIR="$PWD/target"
cargo test --locked
cargo build --release --locked
(cd target && python3 ../tests/render.py release/libaster.so)
(cd target && python3 ../tests/landscape.py release/libaster.so)
(cd target && python3 ../tests/motion.py release/libaster.so)
(cd target && python3 ../tests/presentation.py release/libaster.so)
(cd target && python3 ../tests/wild.py release/libaster.so)
(cd target && python3 ../tests/weather.py release/libaster.so)
(cd target && python3 ../tests/reference.py release/libaster.so)
(cd target && python3 ../tests/bay.py release/libaster.so)
(cd target && python3 ../tests/river.py release/libaster.so)
(cd target && python3 ../tests/settings.py release/libaster.so)
./build-apk.sh
adb install -r target/apk/Aster.apk
```

The build signs with a local test key and runs tests/apk.sh. Keep target/apk/debug.p12 to install updates over a previous local build. If the previous key is unavailable, run `SIDE_BY_SIDE=1 ./build-apk.sh` to install `target/apk/Aster-preview.apk` as a separate app named Aster Preview. An update requires a matching package and certificate. For an x86_64 emulator, add the Rust target x86_64-linux-android and use `EMULATOR=1 ./build-apk.sh` to produce Aster-emulator.apk. Do not distribute the key or use it for store releases.

## Validation

The Rust tests cover deterministic seeds, landmarks, lighting phases, mesh bounds, navigation and resolution recovery. The Java test exercises pinch convergence and reset at simulated 30, 60 and 90 Hz. The portrait and wide EGL tests call the native entry points, check GL errors and compare rendered pixels for orbital reset, descent, framing, light levels and reflections at both quality settings. The APK checks cover signing, alignment, the launcher and both native libraries.

The presentation test holds the camera at 49 m and checks the whole frame at 85%, 70%, 55%, 65%, 75%, 85%, 95% and 100%. The landscape test walks inland twice and checks the canopy, beach rocks and moving blades.

The motion test projects the beach skyline into the camera after a 0.22-radian turn. On Mesa at 1088 × 500 the 95th percentile vertical error was 0.91 px over 461 columns clear of the foreground canopy and falls. Switching quality gave 0.00 px at matched internal resolution. The test also compares the rescaled frame with the original full-resolution image.

The Wild Worlds test checks all seven stops, returns after eviction, checks night glow and crosses streamed cells. The Rust tests include the longitude seam, cache bounds and stable placement across quality tiers.

The reference suite repeats nine fixed views after eviction at 100% and 55%. The bay suite checks noon, sunset and night in orbit and on the beach, reprojects the three silhouettes during a turn and follows the coast from 6× to 18×. See the [captured frames and phone profiling instructions](docs/rework/README.md).

The river suite checks waterfall alignment, the continuous map trace, returns from orbit, depth fade and fog at both resolutions. The settings suite switches presets, distances and meshes while stationary, cycles all mirror tiers at 49 m and checks flash, thunder and sound levels. On Android also verify saved preferences, audio focus and pause/resume.

### Host measurements for 0.9

Run `(cd target && python3 ../tests/timing.py release/libaster.so)` for synchronized Mesa timings. These are medians over 20 warm frames at a 1088 × 500 window. They exclude initial chunk creation.

| 0.9 scene | Full | 55% |
| --- | ---: | ---: |
| Beach | 33.26 ms | 18.07 ms |
| Inland | 37.69 ms | 24.24 ms |
| Storm at the beach | 29.53 ms | 20.53 ms |

The storm sample measures steady rain before the flash. The weather suite checks cloud motion, moving rain, fog, flash brightness and the delayed thunder trigger at both quality levels.

The software renderer missed the 16.67 ms target. Sustained Android performance remains unmeasured. See the [field test](ROADMAP.md#next-field-test) for the device checklist.

To record the seven-stop tour with FFmpeg, use the release library from the build above. Add `--river` after the library path for the 20-second Ultra tour including the river.

```bash
python3 tests/tour.py target/release/libaster.so | ffmpeg -f rawvideo -pix_fmt rgba -s 1088x500 -framerate 24 -i pipe:0 -vf vflip -c:v libx264 -crf 16 -pix_fmt yuv420p -movflags faststart target/Aster-tour.mp4
```
