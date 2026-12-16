# Continuing Aster

Use GitHub repository `BlitzBiteYT/aster-planet` as the shared project record. Fetch `origin/main` and check local changes before starting. Read README.md for setup, ROADMAP.md for upcoming priorities, PLAN.md for the development history and the latest GitHub release for install notes. Keep future plans, tests and handoff notes in version control. Publish builds only when requested.

## Where to work

- Android lifecycle, touch and pinch smoothing live in android/Main.java and android/Zoom.java. Keep the saved choice indices in android/Options.java aligned with configure in src/render.rs and src/quality.rs. The JNI frame entry point is in src/render.rs.
- Camera, frame budget and solar clock live in src/lib.rs. build.rs bakes Aster using src/world.rs. src/planet.rs generates other planets at runtime. Keep the height decoding in src/heights.glsl in sync.
- src/surface.rs coordinates terrain, water reflections, vegetation and sky. src/stream.rs handles cached terrain samples, worker prefetch and culling. Keep global_height aligned with heights.glsl and the biome selection aligned with climate.glsl and palette.glsl. src/scatter.rs builds instanced meshes. src/scatter.vert places them on terrain. Keep placements stable when the camera turns.
- src/weather.rs evaluates the weather clock and thunder trigger. Android actions 20–26 select Auto through Calm. Keep the front calculation aligned with planet.frag and land.frag. tools/thunder.py and tools/ambience.py synthesize the packaged sounds. src/sound.rs computes listener levels and android/Soundscape.java owns audio focus and playback. tests/weather.py checks both quality tiers. Verify audio playback separately on Android.
- src/display.rs scales reduced frames into the fixed window. Restore the active target after reflections. Changing the Android surface size during budget transitions caused intermittent black borders in 0.6.

## Verification and next steps

Run the locked Rust tests, release build and fifteen Python EGL checks listed in README.md. Run the Python checks from target to keep generated files out of Git. The APK script runs Java gesture, journal recovery and pacing tests, then checks APK packaging. Keep signing keys private. For an explicitly requested public build, keep APKs on android-builds. Merge the tested main commit there and pin the APK, video and checksum links in GitHub Releases to the resulting build commit. Keep binaries off main.

For rework stages 0 and 1, keep docs/rework/0.9 immutable. tests/reference.py reads host-only capture metadata and writes nine views per tier. tests/bay.py checks the two opening shots. src/islands.rs and src/islands.vert build and draw the hanging islands in one batch before the vegetation altitude cutoff. Preserve the stage-1 screenshots too.

Stages 2 and 3 add actions 13–15 for river shortcuts. Keep src/drainage.rs, src/river.rs and src/waterways.glsl in sync. Bank refinement in heights.glsl must match the root sampler in stream.rs. Keep the free-camera depth probe off Android. src/models.rs builds the seven close mesh variants. Wildlife in src/life.rs use home cells independent of the observer. Check the [gallery](docs/rework/stage-3/README.md) and rerun tests/river.py and tests/settings.py after changing water or detail settings.

Stages 4 and 5 add android/Atlas.java, android/Journal.java, src/planet.rs, src/travel.rs and src/walk.rs. Read the [address and save contract](docs/rework/stages-4-5.md) before altering generation. Keep the GL thread and terrain workers bound to the same immutable planet. Drop old caches only on a successful swap. Walking and future plot checks must use the same roots and ground as the renderer, independent of graphics settings. Run tests/travel.py and all three Java tests after changing the Atlas.

Wildlands uses generator 2 for new visits. Keep android/Journal.java and src/planet.rs version support aligned. Always use the saved recipe for a known address. Preserve the generator 1 geometry and vegetation rules. The mixed woodland batches follow the original meshes in src/scatter.rs. Test both LODs and the shrub collision exception. Run tests/wildlands.py with --gallery for all eight arrival climates.

Atmosphere uses action 16 for sunrise. Keep palette stream 5 independent of terrain and placement. Apply the palette once after reflections and keep the shared atmospheric lighting in src/palette.glsl aligned across passes. Run tests/atmosphere.py after clock, light or wind changes.

Performance keeps manual graphics overrides independent of Auto. Keep Android pacing in sync with the native frame target. Photo capture overrides resolution for a single frame. Restore the active target and avoid advancing the clock during capture. Run tests/performance.py and use the [profiling and visual survey instructions](docs/rework/performance.md) for renderer changes.

The next priority is sustained Android testing. Use tests/phone.sh on both APKs as described in docs/rework/README.md, then run the ten-minute in-app test. Compare the beach and inland grove with the FPS overlay, then hover near 49 m over the lagoon during quality changes. Watch for black edges and record device, resolution and frame times. Profile dense grass if the grove misses 16.67 ms. The mirror includes the islands and falls on the highest reflection setting. Walking collides with trunks, rocks and lodge footprints. Mirrors exclude vegetation, lodges and wildlife. Foundations adds playable construction. Keep the JNI command and query numbers in src/foundations.rs and android/Expedition.java aligned. Read docs/rework/foundations.md before changing settlement costs, sky stream 6 or the versioned visit payload. Verify both journal formats and rerun tests/foundations.py after changing walking, vegetation or buildings.

Both 0.9 packages retain their 0.7 signing certificate. The side-by-side build uses `space.aster.preview`. Its signing key differs from the old 0.6 build. Updates require the same package ID and original signing key. A fresh checkout generates a different local test key unless one is provisioned securely.
