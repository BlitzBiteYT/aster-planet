# Aster · Performance

The goal is a fluid trip from orbit to the ground and a detailed view wherever the player stops. Keep the skyline, reflected landmarks, nearby foliage, weather and lighting recognizable. Judge both the cost of moving and what remains in a still frame.

## Seven stages

1. **Measure frame times and image changes.** A two-finger tap shows the 95th and 99th percentile frame intervals over the last 240 samples alongside FPS. The host profiler measures nine scenes, including descent, a grove and a storm. A separate survey captures 100 reproducible views across ten generated planets and eight arrival climates.
2. **Adapt to movement.** Auto checks motion and missed deadlines every 250 ms alongside the existing 90-frame budget. It lowers secondary detail before deeper resolution cuts. Recovery starts after 500 ms of stillness when timing allows. With sustained headroom, linear resolution can rise to 1.35 times the usual Auto scale, capped at native. Explicit settings win. The optional Sharp + smooth filter uses edge-aware sampling on reduced frames. Linear remains the default.
3. **Keep the foreground rich.** Reject unsuitable grass before uploading it, thin distant tufts gradually at lower settings and simplify flutter on distant tree billboards. Reuse unchanged species buffers during turns. Plant locations and collision rules stay independent of quality.
4. **Reuse water reflections.** Stationary views can reuse the terrain mirror for up to 66 ms at full detail or 125 ms at reduced detail. Camera changes, lightning, target changes and significant lighting or weather changes trigger refreshes. Waves, highlights and foam still animate. Low inland views skip the mirror when the local height map shows dry ground past the horizon.
5. **Reduce terrain work.** Reject vertices well outside the view before height lookups. Skip subpixel central rings high above the planet while retaining the outer grid. Share one camera ground sample across terrain, vegetation, wildlife and islands on eligible local terrain. Keep the shader path for the river area, transitions, distant regions and underwater tests.
6. **Control streaming and power use.** Prioritize nearby chunks along the predicted path. Limit new speculative requests to 16 per collection and budget 4 MiB for cached roots, retaining visible chunks even if they exceed that target. Missing visible chunks can still take synchronous work. Battery saver and thermal pressure cap rendering at 30 fps. Android 10 and later expose thermal status. Pressure eases after a ten-second cooldown. The optional idle limit engages after 1.5 seconds.
7. **Give stills a separate quality setting.** Hold the scene in Photo to freeze animation, set the sun, cycle a temporary sky or save a PNG. Photo uses an Ultra preview when cool, subject to manual overrides. A frozen preview stops requesting frames after 2.5 seconds of inactivity. Capture renders at native resolution or uses a one-frame 2× render and downsamples to native. Heat, power saving, windows over 2.6 megapixels and render target limits can force native capture. Exit restores graphics and sky settings. The chosen solar phase persists.

## Host results

Compared Atmosphere `14b32a5` with Performance `a6e64da` using release builds on the same Linux host. Mesa software rendering, 1088 × 500, 100% internal resolution, 45 measured frames per scene after warmup. Each sample ends with `glFinish`. The simulation receives 17 ms per frame to keep both runs on the same timeline. These numbers describe one pair of runs. They cannot predict Android FPS or sustained thermal behavior.

| Scene | Median before (ms) | Median after (ms) | Median reduction | p95 before (ms) | p95 after (ms) |
| --- | ---: | ---: | ---: | ---: | ---: |
| Orbit | 18.01 | 17.52 | 2.7% | 29.23 | 24.26 |
| Descent | 103.01 | 100.71 | 2.2% | 238.57 | 233.61 |
| Beach | 91.44 | 67.33 | 26.4% | 156.48 | 92.85 |
| Grove | 107.71 | 87.97 | 18.3% | 133.61 | 106.78 |
| Lagoon | 106.74 | 83.58 | 21.7% | 119.50 | 112.30 |
| River | 108.22 | 86.05 | 20.5% | 128.76 | 109.38 |
| Storm | 94.72 | 74.57 | 21.3% | 102.51 | 104.61 |
| Sunset | 90.82 | 70.54 | 22.3% | 104.34 | 107.87 |
| Night | 89.76 | 71.25 | 20.6% | 115.42 | 97.22 |

The surface scenes saw the largest median improvements. Orbit and descent moved in the opposite direction in an earlier run under load, so their small changes are inconclusive. The p95 rose in storm and sunset. The slowest lagoon frame increased from 135 to 251 ms and the slowest descent frame from 269 to 300 ms. With 45 samples, p99 represents a single frame. Use longer runs to investigate these stalls.

Peak process RSS in the nine-scene run rose from 170 to 206 MiB. A separate five-lap beach, river, storm and night test measured about 153 MiB resident at the end of the first Performance lap and 154 MiB at the end of the fifth. This shorter route did not reproduce the higher peak. Process memory includes the host graphics driver. Check device memory during repeated travel and capture before raising budgets.

## Visual comparison

The seeded survey used High at 544 × 250. The average absolute change per RGB channel across the 100 views was 0.055 on a 0–255 scale. The largest single-view mean was 1.112. The three most changed scenes are below. Inspect fine branches and terrain edges at full size. A small average can hide a local artifact.

| Atmosphere | Performance |
| --- | --- |
| ![World 2 wooded hillside before](performance/2-3-before.png) | ![World 2 wooded hillside after](performance/2-3-after.png) |
| ![World 4 canopy before](performance/4-3-before.png) | ![World 4 canopy after](performance/4-3-after.png) |
| ![World 5 landing before](performance/5-0-before.png) | ![World 5 landing after](performance/5-0-after.png) |

Three viewpoints (`7-4`, `9-1`, `26-4`) face dark, low-contrast terrain in both builds. They remain candidates for camera and framing improvements. The survey checks repeatable stills. Check popping, motion and recovery separately on a phone.

## Reproduce

Build the Atmosphere commit first with `cargo build --release --locked` and keep a copy of its host library as `target/atmosphere.so` in the Performance checkout. Follow the [build instructions](../../README.md#test-and-build-on-linux-x86-64) for Performance. Run the commands sequentially on an idle machine.

```bash
cd target
python3 ../tests/profile_frames.py ./atmosphere.so --frames 45 > before.csv
python3 ../tests/profile_frames.py release/libaster.so --frames 45 > after.csv
python3 ../tests/profile_frames.py release/libaster.so --low > low.csv
python3 ../tests/profile_memory.py ./atmosphere.so > memory-before.csv
python3 ../tests/profile_memory.py release/libaster.so > memory-after.csv
python3 ../tests/viewpoints.py ./atmosphere.so control
python3 ../tests/viewpoints.py release/libaster.so final-views control
```

The frame profiler includes submission time, synchronized frame time, slowest 1% FPS, peak RSS and GPU timer results where supported. The reduced run locks detail and resolution to match Auto at 55. The survey writes PNGs and a JSON manifest with poses and differences. Keep the raw reference directory for future comparisons.

## Android validation

The locked Rust suite passed 27 unit and 10 contract tests. All 14 EGL checks passed, including the Wildlands gallery and the new performance check. The three Java test programs and local ARMv7 and ARM64 APK packaging, alignment and signature checks passed.

The following checks still need a physical Android device.

1. Set `NDK` and run `tests/phone.sh target/apk/Aster.apk` for each build on the same phone. Record device, OS, display resolution and starting temperature.
2. Spend ten minutes moving between the beach, grove and lagoon. Watch p95 and p99 in the two-finger overlay. Turn quickly, then stop. Check that foliage stays planted and clarity returns without borders or repeated resolution jumps. Hover at 49 m and switch mirror settings during a storm.
3. Travel repeatedly between planets and check memory after each return. Compare 60 fps, 30 when idle and Battery saver. Record thermal status and recovery after cooling.
4. Open Photo, freeze the scene and change sky and time. Save both PNG options, cancel the picker once and resume after backgrounding. Check orientation, colors, dimensions, absent controls and restored preferences. Confirm native fallback during power saving.
