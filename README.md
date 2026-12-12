# Aster 0.7 · Living Shores

A procedural planet explorer built in Rust and OpenGL ES 3.0 for Android 6+ on ARMv7 and ARM64. Open it in landscape for a wide view of the volcanic bay. The scene below is the opening view.

![The Sunward Isles in daylight](docs/beach.png)

**[Download 0.7 and read install notes](https://github.com/BlitzBiteYT/aster-planet/releases/tag/v0.7.0) · [Contributor handoff](AGENTS.md)** · [Engine plan](PLAN.md) · [Motion checks](tests/motion.py)

## Exploring the planet

| Gesture | Effect |
| --- | --- |
| Hold one finger still | Switch between the sunset overlook and daylight beach. From orbit this lands on the beach. |
| Tap once on the surface | Step through daylight, sunset, twilight and night. The six-minute clock keeps running. |
| Double tap | Return to orbit and reset the clock. |
| Pinch or spread | Ascend or descend between orbit and 2 m above the surface. |
| Drag | Rotate the planet in orbit. Near the ground, drag horizontally to turn and vertically to move. |
| Tap with two fingers | Show or hide altitude, FPS and internal resolution. |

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

- **Orbit** uses a 2048 × 1024 global atlas, elevation and moisture data and a 512 × 512 ridge tile. The same 1024 × 1024 local elevation and slope field supplies the archipelago to the orbit and ground shaders. From 6× to 8× the regional map blends into a scale-matched overhead terrain mesh. Perspective and tilt follow after 12×. Android applies pinch changes in log space to smooth large input steps.
- **Terrain** uses nested world-space grids. The center spans 76 × 76 cells at about 4.88 m spacing. Outer rings double the spacing and join their parents along the boundary. Camera turns leave the underlying vertices in place. The reflection uses the same technique with 48 × 48 cells per level.
- **Color** comes from a shared shader palette for sand, grass, rock and snow. Broad slope normals, warm sun, blue skylight and moonlight give the mountains depth. The old [photo materials](assets/README.md) remain in the source archive for prior versions and are excluded from the app.
- **Water** combines a mirrored terrain draw, distorted reflections, sky light, glints, shallow color and a thin foam band. Reflections fade out between 115 and 240 m clearance. The sea is a flat surface with animated shading. The distant ocean, terrain shadows and atmosphere are approximations.
- **Surface detail** uses three instanced draws for faceted trees, paired rocks and grass. Seeded cells supply size, rotation and color. The renderer skips cells beyond the view and samples terrain at each root. Trees reach 132 m, rocks 48 m, and grass has a dense 13 m layer plus scattered taller tufts out to 34 m. These details fade with distance and altitude. Shadows under objects are approximate. The mirror draws terrain only.
- **Performance** targets 16.67 ms with a cap of 850,000 pixels. The sky draws last to avoid shading hidden pixels. Every 90 frames the controller can adjust internal dimensions from 55% to 100%. At 75% or lower it halves the reflection dimensions and reduces each tuft from six blades to three. The terrain mesh stays the same. The surface uses at most six draws including the mirror.
- **Presentation** keeps the Android window size stable during quality changes. Full quality renders directly. Lower settings use a reusable color and depth buffer followed by a linear blit to the entire window. This avoids a frame with a smaller viewport and black borders while Android resizes the surface.

The camera follows sampled terrain without a collision controller. Near the poles the local projection can stretch, and distant reflections can diverge from their silhouettes. The regional map shares the current solar phase and gradually returns to fixed lighting as the entire globe comes into view. The FPS readout measures draw callbacks. A physical device is needed for frame pacing and sustained performance measurements.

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
./build-apk.sh
adb install -r target/apk/Aster.apk
```

The build signs with a local test key and runs tests/apk.sh. Keep target/apk/debug.p12 to install updates over a previous local build. If the previous key is unavailable, run `SIDE_BY_SIDE=1 ./build-apk.sh` to install `target/apk/Aster-preview.apk` as a separate app named Aster 0.7. Do not distribute the key or use it for store releases.

## Validation

The Rust tests cover deterministic seeds, landmarks, lighting phases, mesh bounds, navigation and resolution recovery. The Java test exercises pinch convergence and reset at simulated 30, 60 and 90 Hz. The portrait and wide EGL tests call the native entry points, check GL errors and compare rendered pixels for orbital reset, descent, framing, light levels and reflections at both quality settings. The APK checks cover signing, alignment, the launcher and both native libraries.

The presentation test holds the camera at 49 m and checks the whole frame at 85%, 70%, 55%, 65%, 75%, 85%, 95% and 100%. The landscape test walks inland twice and checks the canopy, beach rocks and moving blades.

The motion test projects the beach skyline into the camera after a 0.22-radian turn. On Mesa at 1088 × 500 the 95th percentile vertical error was 0.96 px over 582 columns clear of the foreground canopy. Switching quality gave 0.00 px at matched internal resolution. The test also compares the rescaled frame with the original full-resolution image.

In a local software-rendering comparison at 1088 × 500, the median time for a synchronized frame over 20 warm samples was 29.5 ms (0.6) and 29.6 ms (0.7) on the beach. Looking inland it was 31.6 ms and 38.0 ms respectively. With 0.7 at 55% the same two views took 19.9 ms and 25.0 ms. These host timings depend on the machine. On Android, use the two-finger overlay to check sustained frame rate in the grove and over the lagoon while the resolution changes.

To record the scripted turn, zoom and lighting presets with FFmpeg, use the release library from the build above.

```bash
python3 tests/flyby.py target/release/libaster.so | ffmpeg -f rawvideo -pix_fmt rgba -s 1088x500 -framerate 24 -i pipe:0 -vf vflip -c:v libx264 -crf 16 -pix_fmt yuv420p -movflags faststart target/Aster-0.7.mp4
```
