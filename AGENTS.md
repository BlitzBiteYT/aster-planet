# Continuing Aster

Use GitHub repository `BlitzBiteYT/aster-planet` as the shared project record. Fetch `origin/main` and check local changes before starting. Read README.md for setup, ROADMAP.md for upcoming priorities, PLAN.md for the development history and the latest GitHub release for install notes. Keep future plans, tests and handoff notes in version control. Publish builds only when requested.

## Where to work

- Android lifecycle, touch and pinch smoothing live in android/Main.java and android/Zoom.java. The JNI frame entry point is in src/render.rs.
- Camera, frame budget and solar clock live in src/lib.rs. Terrain is baked by build.rs using src/world.rs. Keep the height decoding in src/heights.glsl in sync.
- src/surface.rs coordinates terrain, water reflections, vegetation and sky. src/stream.rs handles cached terrain samples, worker prefetch and culling. Keep global_height aligned with heights.glsl and the biome selection aligned with climate.glsl and palette.glsl. src/scatter.rs builds instanced meshes. src/scatter.vert places them on terrain. Keep placements stable when the camera turns.
- src/weather.rs evaluates the weather clock and thunder trigger. Android actions 20–25 select Auto through Fog. Keep the front calculation aligned with planet.frag and land.frag. tools/thunder.py creates the packaged WAV. tests/weather.py checks both quality tiers. Verify audio playback separately on Android.
- src/display.rs scales reduced frames into the fixed window. Restore the active target after reflections. Changing the Android surface size during budget transitions caused intermittent black borders in 0.6.

## Verification and next steps

Run the locked Rust tests, release build and eight Python EGL checks listed in README.md. Run the Python checks from target to keep generated files out of Git. The APK script runs Java gesture and APK packaging tests. Keep signing keys private and APKs on android-builds. Merge the tested main commit there and pin the APK, video and checksum links in GitHub Releases to the resulting build commit. Keep binaries off main.

For rework stages 0 and 1, keep docs/rework/0.9 immutable. tests/reference.py reads host-only capture metadata and writes nine views per tier. tests/bay.py checks the two opening shots. src/islands.rs and src/islands.vert build and draw the hanging islands in one batch before the vegetation altitude cutoff. Keep their sky gaps clear for stage 2 and match the terrain depth curve in heights.glsl.

The next priority is sustained Android testing. Use tests/phone.sh on both APKs as described in docs/rework/README.md, then run the ten-minute in-app test. Compare the beach and inland grove with the FPS overlay, then hover near 49 m over the lagoon during quality changes. Watch for black edges and record device, resolution and frame times. Profile dense grass if the grove misses 16.67 ms. The objects have no collision or mirror pass.

Both 0.9 packages retain their 0.7 signing certificate. The side-by-side build uses `space.aster.preview`. Its signing key differs from the old 0.6 build. Updates require the same package ID and original signing key. A fresh checkout generates a different local test key unless one is provisioned securely.
