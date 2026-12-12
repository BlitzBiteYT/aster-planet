# Continuing Aster

Use GitHub repository `BlitzBiteYT/aster-planet` as the shared project record. Fetch `origin/main` and check local changes before starting. Read README.md for setup, PLAN.md for the development history and the latest GitHub release for install notes. Keep future plans, tests and handoff notes in version control. Publish builds only when requested.

## Where to work

- Android lifecycle, touch and pinch smoothing live in android/Main.java and android/Zoom.java. The JNI frame entry point is in src/render.rs.
- Camera, frame budget and solar clock live in src/lib.rs. Terrain is baked by build.rs using src/world.rs. Keep the height decoding in src/heights.glsl in sync.
- src/surface.rs coordinates terrain, water reflections, vegetation and sky. src/scatter.rs builds instanced meshes and culls cells. src/scatter.vert places them on terrain. Keep placements stable when the camera turns.
- src/display.rs scales reduced frames into the fixed window. Restore the active target after reflections. Changing the Android surface size during budget transitions caused intermittent black borders in 0.6.

## Verification and next steps

Run the locked Rust tests, release build and four Python EGL checks listed in README.md. Run the Python checks from target to keep generated files out of Git. The APK script runs Java gesture and APK packaging tests. Keep signing keys private and APKs in GitHub Releases.

For 0.7, host tests passed. The next priority is sustained Android testing. Compare the beach and inland grove with the FPS overlay, then hover near 49 m over the lagoon during quality changes. Watch for black edges and record device, resolution and frame times. Profile dense grass if the grove misses 16.67 ms. The objects have no collision or mirror pass.

The side-by-side build uses `space.aster.preview`. Its signing key differs from the old 0.6 build. Updates require the same package ID and original signing key. A fresh checkout generates a different local test key unless one is provisioned securely.
