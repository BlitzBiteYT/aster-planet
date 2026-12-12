# Aster

Explore a seeded planet on Android 6+ with OpenGL ES 3.0 and an ARMv7 or ARM64 CPU. Drag to orbit, pinch from 1× to 12× and double-tap to reset. The initial hint becomes a frame rate and internal resolution readout after about six seconds.

<img src="docs/orbit.png" width="40%" alt="Orbit view"> <img src="docs/region.png" width="40%" alt="Regional view">

Both images come from the native renderer on Mesa. Android adds the text overlay.

## Engine

Rust owns the world, orbit camera, frame budget and GL rendering. Java forwards gestures and manages the Android surface. Change seed 734 in build.rs to bake another planet. Spherical noise generates a 2048 × 1024 RGBA atlas with shaded biomes in RGB and clouds in alpha. The GPU samples it in a single full-screen triangle with a separate cloud offset and extra detail at higher zoom. This is a spherical surface with baked relief. Zoom stops at regional scale and there is no ground traversal.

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

The plan and test commits precede implementation. Rust contracts cover seeded world generation, navigation and resolution recovery. The EGL test initializes the native entry points, draws four views, compares pixel data and checks GL errors. Package tests verify signatures, alignment, launcher and both ARM libraries.

60 FPS is a device target. The renderer caps the surface at 850,000 pixels and adjusts each dimension between 55% and 100% of that capped size in response to 90-frame timing windows. The counter measures draw callbacks, which may differ from presented frames.

To measure on an entry-level phone, set the display to 60 Hz, warm up for a minute, then record 60 seconds each at orbit and maximum zoom while dragging. Use Android System Trace FrameTimeline on Android 12+ to check presented FPS, missed deadlines and the 95th percentile frame time against 16.67 ms. Record phone model, OS and internal resolution. Repeat after five minutes to check thermal throttling. No physical phone result is available yet.
