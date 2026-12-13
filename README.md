# Aster · Palm Strand rework

A procedural planet explorer built in Rust and OpenGL ES 3.0 for Android 6+ on ARMv7 and ARM64. Open it in landscape to see the three floating islands above the volcanic bay.

![Palm Strand on main with faceted cliffs, floating islands and turquoise shallows](docs/rework/stage-1/strand-noon-100.png)

**[Download the Stage 1 APKs and read install notes](https://github.com/BlitzBiteYT/aster-planet/releases/tag/v0.9.0-rework.1)** · [14-second tour](https://github.com/BlitzBiteYT/aster-planet/raw/59bd7c58e1db63be5bd879b4b361acce4f770713/Aster-Palm-Strand.mp4) · [Build from source](#test-and-build-on-linux-x86-64)

For a fresh install, choose **Aster.apk**. If you already have the original Aster installed, choose **Aster-preview.apk** to keep both. If you have only the older preview, choose **Aster.apk**. Stage 1 uses a different test certificate from [0.9 Weather and Sky](https://github.com/BlitzBiteYT/aster-planet/releases/tag/v0.9.0), so Android blocks in-place updates.

The opening image and [Stage 1 gallery](docs/rework/README.md) show the new renderer. The original tour images below show 0.9. Waterfalls are planned for stage 2.

[Rework plan](rework.md) · [Roadmap](ROADMAP.md) · [Contributor handoff](AGENTS.md) · [Engine plan](PLAN.md) · [Motion checks](tests/motion.py)

## Weather and Sky

Tap **Sky · Auto** in the top-right corner to cycle through **Clear → Clouds → Rain → Storm → Fog → Auto** without moving the camera. The solar controls work independently. Auto moves a front over the lagoon every 90 seconds. Jumping to a tour stop or resetting to orbit restarts the weather clock and keeps your mode.

**Lightning and sound** — Auto and Storm can produce a bright flash and delayed thunder. Choose Clear, Clouds, Rain or Fog to avoid lightning. Thunder uses Android media volume.

<img src="docs/cloudy.png" width="49%" alt="Moving clouds over Palm Strand"> <img src="docs/rain.png" width="49%" alt="Rain crossing the bay">

<img src="docs/bolt.png" width="49%" alt="Lightning over the lagoon"> <img src="docs/fog.png" width="49%" alt="Fog veiling the foothills">

The sky, cloud shadows and overhead map sample a moving seeded cloud texture. The cloud deck and screen-space rain are visual approximations. Fog thickens with distance and settles in low areas. Rain and lightning fade out between 380 and 1,280 m clearance. Below or at 75% quality the renderer skips the second cloud layer and moving cloud shadows and reduces rain from 1,152 to 512 streaks in one draw.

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
| Palm Strand | Folded palm fronds, wind-blown grass and shallow water |
| Western Caldera | Sunset over the twin lakes |
| Pine Valley | Layered evergreen crowns and cool green slopes |
| Golden Savanna | Flat-topped acacias and yellow grass |
| Red Mesa | Sandstone bands, cacti and three wind-cut towers |
| Glacier Lake | A frozen basin below a snowy ridge |
| Ember Basin | A glowing lava field at sunset. Tap twice with a pause between taps to see it at night. |

<img src="docs/pine.png" width="49%" alt="Pine Valley"> <img src="docs/gold.png" width="49%" alt="Golden Savanna">

<img src="docs/mesa.png" width="49%" alt="Red Mesa"> <img src="docs/ice.png" width="49%" alt="Glacier Lake">

![Ember Basin at sunset](docs/fire.png)

### Inland grove

Turn around at the beach and drag vertically to walk inland. The tufts thin out near the tide line. Trees and boulders stay in the same places when you turn or return.

![Sunlit trees, rocks and two layers of grass behind the beach](docs/grove.png)

### Western caldera

The same viewpoint at sunset, twilight and night. The sun moves more slowly near the horizon.

![Sunset over the twin lakes](docs/lookout.png)

<img src="docs/afterglow.png" width="49%" alt="Twilight in the caldera"> <img src="docs/stars.png" width="49%" alt="Stars over the mountain pass">

### From the strand to the sky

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
- **Surface detail** uses instanced trees, cacti, rocks and grass. Crown width follows each seed, with contact shading centered on the roots. The three floating rock meshes above Palm Strand share a static buffer. They shrink out of view between 4.6 and 6.6 km from the camera. Distant trees switch to five-triangle silhouettes at 80–110 m. They fade by 360 m at full quality or 255 m at reduced quality. Rocks reach 48 m and grass reaches 13 m with taller tufts out to 34 m. Objects fade with altitude. The mirror draws terrain only.
- **Performance** targets 16.67 ms with a cap of 850,000 pixels. The sky draws last to avoid shading hidden pixels. Every 90 frames the controller can adjust internal dimensions from 55% to 100%. At 75% or lower it halves the reflection dimensions and reduces each tuft from six blades to three. The terrain mesh stays the same. The surface uses at most thirteen draws including the floating islands, mirror and rain.
- **Presentation** keeps the Android window size stable during quality changes. Full quality renders directly. Lower settings use a reusable color and depth buffer followed by a linear blit to the entire window. This avoids a frame with a smaller viewport and black borders while Android resizes the surface.

The camera follows sampled terrain without a collision controller. Tree silhouettes can change visibly on approach. Surface objects stop beyond about 63° latitude, where the local projection stretches, and distant reflections can diverge from their silhouettes. The regional map and globe now follow the selected solar phase. The amber satellite is decorative. The floating islands have no collision or water reflections. The FPS readout measures draw callbacks. A physical device is needed for frame pacing and sustained performance measurements.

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
./build-apk.sh
adb install -r target/apk/Aster.apk
```

The build signs with a local test key and runs tests/apk.sh. Keep target/apk/debug.p12 to install updates over a previous local build. If the previous key is unavailable, run `SIDE_BY_SIDE=1 ./build-apk.sh` to install `target/apk/Aster-preview.apk` as a separate app named Aster 0.9. Do not distribute the key or use it for store releases.

## Validation

The Rust tests cover deterministic seeds, landmarks, lighting phases, mesh bounds, navigation and resolution recovery. The Java test exercises pinch convergence and reset at simulated 30, 60 and 90 Hz. The portrait and wide EGL tests call the native entry points, check GL errors and compare rendered pixels for orbital reset, descent, framing, light levels and reflections at both quality settings. The APK checks cover signing, alignment, the launcher and both native libraries.

The presentation test holds the camera at 49 m and checks the whole frame at 85%, 70%, 55%, 65%, 75%, 85%, 95% and 100%. The landscape test walks inland twice and checks the canopy, beach rocks and moving blades.

The motion test projects the beach skyline into the camera after a 0.22-radian turn. On Mesa at 1088 × 500 the 95th percentile vertical error was 0.88 px over 582 columns clear of the foreground canopy. Switching quality gave 0.00 px at matched internal resolution. The test also compares the rescaled frame with the original full-resolution image.

The Wild Worlds test checks all seven stops, returns after eviction, checks night glow and crosses streamed cells. The Rust tests include the longitude seam, cache bounds and stable placement across quality tiers.

The reference suite repeats nine fixed views after eviction at 100% and 55%. The bay suite checks noon, sunset and night in orbit and on the beach, reprojects the three silhouettes during a turn and follows the coast from 6× to 18×. See the [captured frames and phone profiling instructions](docs/rework/README.md).

### Host measurements for 0.9

Run `(cd target && python3 ../tests/timing.py release/libaster.so)` for synchronized Mesa timings. These are medians over 20 warm frames at a 1088 × 500 window. They exclude initial chunk creation.

| 0.9 scene | Full | 55% |
| --- | ---: | ---: |
| Beach | 33.26 ms | 18.07 ms |
| Inland | 37.69 ms | 24.24 ms |
| Storm at the beach | 29.53 ms | 20.53 ms |

The storm sample measures steady rain before the flash. The weather suite checks cloud motion, moving rain, fog, flash brightness and the delayed thunder trigger at both quality levels.

The software renderer missed the 16.67 ms target. Sustained Android performance remains unmeasured. See the [field test](ROADMAP.md#next-field-test) for the device checklist.

To record the seven-stop tour with FFmpeg, use the release library from the build above.

```bash
python3 tests/tour.py target/release/libaster.so | ffmpeg -f rawvideo -pix_fmt rgba -s 1088x500 -framerate 24 -i pipe:0 -vf vflip -c:v libx264 -crf 16 -pix_fmt yuv420p -movflags faststart target/Aster-tour.mp4
```
