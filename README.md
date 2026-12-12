# Aster

Explore a seeded planet on Android 6+ with OpenGL ES 3.0 and an ARMv7 or ARM64 CPU. Drag to orbit and spread two fingers repeatedly to descend. The camera tilts automatically as you approach the ground. At 512× the camera follows the terrain at a nominal 2 m above land or water. Drag horizontally to turn and vertically to travel. Pinch inward to climb or double-tap to reset. The readout shows clearance above ground level (AGL), frame rate and internal resolution.

<img src="docs/orbit.png" width="40%" alt="Orbit view"> <img src="docs/region.png" width="40%" alt="Regional view">

### Ground materials in 0.4

Same position and altitude in 0.3 (left) and 0.4 (right).

<img src="docs/surface-v03.png" width="40%" alt="Previous ground view"> <img src="docs/surface.png" width="40%" alt="Scanned surfaces and grass under the new sky">

### Descent and coast

<img src="docs/valley.png" width="40%" alt="Descent into the valley"> <img src="docs/coast.png" width="40%" alt="Shallow water and cloud reflections">

### 12× comparison

Version 0.1 on the left and 0.2 on the right, at the same coordinates.

<img src="docs/previous.png" width="40%" alt="Old summit"> <img src="docs/summit.png" width="40%" alt="New summit">

All images come from the native renderer on Mesa. Android adds the text overlay. At the center of these images, mean adjacent green-channel difference increased from 2.01 to 5.28 on a 0–255 scale. This measures local contrast in one region. It cannot measure FPS or distinguish detail from artifacts, so inspect the full images as well.

## Engine

Rust owns the world, orbit camera, frame budget and GL rendering. Java forwards gestures and manages the Android surface. Change seed 734 in build.rs to bake another planet. Spherical noise generates a 2048 × 1024 RGBA atlas with shaded biomes in RGB and clouds in alpha. The GPU samples it in a single full-screen triangle with a separate cloud offset and extra detail at higher zoom. The spherical orbit view uses simulated relief through 12×.

At 1.35× the shader starts blending in a second 2048 × 1024 elevation and moisture atlas plus a 512 × 512 tile of ridges with wrapped slope data. At 3.9× the detailed surface fully replaces the base colors. The shader samples ridges at two scales, lights the slopes and separates moving cloud shadows from the cloud layer. At orbit these extra texture reads are skipped. The two new textures add about 6.7 MiB including mipmaps.

## Lighting and materials

The surface shader blends [five CC0 scans](assets/README.md) according to elevation, slope, moisture and view distance. The color and normal arrays have eleven ETC2 mip levels and occupy 6.67 MiB in total. They are bundled for offline use. No external image libraries are needed for a normal build.

Warm direct light, cool skylight, approximate basin shading and a highlight rolloff share the scene with wind-driven clouds. Water combines three ripple scales, a view-dependent reflection of the procedural sky and sunlight glints. The reflections and shadows are approximations. There is no ray tracing or shadow map.

Below 10 m a separate draw adds grass on suitable soil. The full mesh setting allows up to nine blades per clump and the reduced setting four. Grass fades out with distance. At higher altitudes several fine texture reads are skipped. On steep slopes some projected textures can still stretch.

## Surface renderer

Between 12× and 17× the orbital view fades into a perspective terrain patch generated around the current coordinates. A vertex shader samples the same elevation and moisture field, adds smaller mountain features and bends the patch for planetary curvature. Depth testing lets nearer ridges hide distant slopes. The separate sky pass supplies the horizon and clouds.

Rows are spaced exponentially to concentrate triangles in the foreground. Two static index buffers cover 160 × 160 or 96 × 96 cells (51,200 or 18,432 triangles). The engine uses the smaller mesh at 75% resolution scale or below. No terrain downloads or mesh uploads are needed during travel.

The patch is a local approximation. Small features blend in during descent and the pole projection can distort landforms. The camera follows sampled height without a physics controller. Water has a flat mesh with animated shading.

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
./build-apk.sh
adb install -r target/apk/Aster.apk
```

The build signs with a local test key and runs tests/apk.sh. Keep target/apk/debug.p12 to install updates over a previous local build. A different key requires uninstalling the old prototype first. Do not distribute the key or use it for store releases.

## Validation

The plan and test commits precede implementation. Rust contracts cover seeded world generation, navigation and resolution recovery. The EGL test initializes the native entry points, draws orbital, descent and surface views, compares pixel data and checks GL errors. Package tests verify signatures, alignment, launcher and both ARM libraries.

60 FPS is a device target. The renderer caps the surface at 850,000 pixels and adjusts each dimension between 55% and 100% of that capped size in response to 90-frame timing windows. The counter measures draw callbacks, which may differ from presented frames.

To measure on an entry-level phone, set the display to 60 Hz, warm up for a minute, then record 60 seconds each at orbit and maximum zoom while dragging. Use Android System Trace FrameTimeline on Android 12+ to check presented FPS, missed deadlines and the 95th percentile frame time against 16.67 ms. Record phone model, OS and internal resolution. Repeat after five minutes to check thermal throttling. The reported phone baseline for 0.1 was 60–90 FPS on a 90 Hz display. Version 0.4 still needs a phone measurement.
