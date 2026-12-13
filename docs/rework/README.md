# Palm Strand renderer checks

## Stages 2 and 3 • Waterfalls and wildlife

[Current native gallery, model counts and test instructions](stage-3/README.md)

[![The river at the foot of the volcano](stage-3/estuary-100.png)](stage-3/README.md)

The galleries below preserve the previous builds. Use the matching Git revision when comparing against old captures. To include the current build in the ARM comparison, run `tests/phone.sh target/apk/Aster.apk > target/phone-stage-3.txt` after building.

## Stage 1 • Orbit to Palm Strand

These frames come from the native renderer with seed 734, Auto weather at zero seconds and fixed solar presets. The two shots match the opening beats of the [storyboard](../rework-storyboard.png). The green rims and crystal seams mark three floating islands. These captures predate the falls.

| Solar preset | 01 · Choose a coast | 02 · Land on Palm Strand |
| --- | --- | --- |
| Noon | ![Globe at noon](stage-1/orbit-noon-100.png) | ![Lagoon at noon](stage-1/strand-noon-100.png) |
| Sunset | ![Sunset from orbit](stage-1/orbit-sunset-100.png) | ![Sunset across the lagoon](stage-1/strand-sunset-100.png) |
| Night | ![Nightside and amber satellite](stage-1/orbit-night-100.png) | ![Stars over the floating islands](stage-1/strand-night-100.png) |

**Reduced resolution** · Orbit at [noon](stage-1/orbit-noon-55.png), [sunset](stage-1/orbit-sunset-55.png) and [night](stage-1/orbit-night-55.png) · Palm Strand at [noon](stage-1/strand-noon-55.png), [sunset](stage-1/strand-sunset-55.png) and [night](stage-1/strand-night-55.png)

Recreate both tiers with `(cd target && python3 ../tests/bay.py release/libaster.so)` after building. Look in `target/bay` for the 12 PNGs. The test also turns 0.22 radians and checks where the island silhouettes move. It follows the far shore from 6× to 18× at both resolutions. At 12× and 12.01× the center shoreline stayed 36 pixels above the midpoint on this host.

### Side by side in Clear weather

| View | 0.9 | Stage 1 |
| --- | --- | --- |
| Beach | ![Original beach](0.9/palm-strand-100.png) | ![New beach](stage-1/palm-strand-100.png) |
| Inland | ![Original grove](0.9/grove-100.png) | ![New grove](stage-1/grove-100.png) |
| 49 m | ![Original lagoon](0.9/lagoon-49m-100.png) | ![New lagoon](stage-1/lagoon-49m-100.png) |

## Stage 0 • 0.9 reference

These are native GLES frames of [the original renderer](https://github.com/BlitzBiteYT/aster-planet/tree/084ce00da91202aa72b6ef31cc4a33ae1e435e2f) on Mesa llvmpipe. Each image was checked against a build from before the host capture hook was added. Leave this directory of 0.9 frames intact when making new comparisons.

| Location | 100% · 1088 × 500 | 55% · 598 × 275 scaled to the same window |
| --- | --- | --- |
| Palm Strand | [Full](0.9/palm-strand-100.png) | [Reduced](0.9/palm-strand-55.png) |
| Western Caldera | [Full](0.9/western-caldera-100.png) | [Reduced](0.9/western-caldera-55.png) |
| Pine Valley | [Full](0.9/pine-valley-100.png) | [Reduced](0.9/pine-valley-55.png) |
| Golden Savanna | [Full](0.9/golden-savanna-100.png) | [Reduced](0.9/golden-savanna-55.png) |
| Red Mesa | [Full](0.9/red-mesa-100.png) | [Reduced](0.9/red-mesa-55.png) |
| Glacier Lake | [Full](0.9/glacier-lake-100.png) | [Reduced](0.9/glacier-lake-55.png) |
| Ember Basin | [Full](0.9/ember-basin-100.png) | [Reduced](0.9/ember-basin-55.png) |
| Inland grove | [Full](0.9/grove-100.png) | [Reduced](0.9/grove-55.png) |
| Lagoon at 49 m | [Full](0.9/lagoon-49m-100.png) | [Reduced](0.9/lagoon-49m-55.png) |

[Capture manifest](0.9/manifest.json) · [Rework plan](../../rework.md)

[Host timing at 100%](0.9/mesa-100.txt) · [Host timing at 55%](0.9/mesa-55.txt) · Single runs of `tests/arrival.c` on Linux llvmpipe. These include synchronization and CPU software rendering.

Use the [Linux test setup](../../README.md#test-and-build-on-linux-x86-64). From the repository root run

```sh
cargo build --release --locked
(cd target && python3 ../tests/reference.py release/libaster.so)
```

The script writes the **current** build to `target/reference`. It sets Clear, uses a zero time step and preserves the tour's solar presets (sunset at the caldera and Ember Basin, daylight elsewhere). It runs the real quality controller, repeats each route after visiting distant cells and checks identical raw frames across visits. The manifest records the actual seed, pose, clocks, input steps, GL device and hashes of the bottom-up RGBA buffers. Compare hashes within one build and driver. Use the PNGs for visual comparisons across renderers.

## Host comparison • 0.9 → stage 1

[All 108 measurements across nine views](stage-1/mesa.csv) · Linux x86-64 · Mesa 25.0.7 llvmpipe · 1088 × 500 · Clear

Each column shows the median of three runs in milliseconds. The middle run reversed the order of the two builds. The first beach draw includes work that later stops can reuse. Read the raw runs for outliers. These synchronized software renders missed the 16.67 ms target on both versions.

| View | Quality | Arrival | Warm median | Warm p95 |
| --- | --- | --- | --- | --- |
| Beach | 100% | 61.84 → 77.95 | 31.94 → 34.02 | 38.49 → 41.06 |
| Beach | 55% | 50.80 → 54.09 | 20.28 → 21.27 | 24.98 → 24.94 |
| Grove | 100% | 44.27 → 46.67 | 40.57 → 41.21 | 49.68 → 44.87 |
| Grove | 55% | 26.77 → 27.64 | 25.05 → 24.91 | 30.17 → 30.74 |
| Lagoon at 49 m | 100% | 39.44 → 39.79 | 39.89 → 41.60 | 50.07 → 47.33 |
| Lagoon at 49 m | 55% | 26.43 → 22.88 | 22.79 → 23.68 | 27.75 → 29.32 |

To repeat on a Linux host with GLES and EGL development headers, run these commands once per checkout after building the release library. Use the same `tests/arrival.c` for both libraries.

```sh
cc -O2 tests/arrival.c -Ltarget/release -laster -lEGL -lGLESv2 -lm -o target/arrival
for percent in 100 55; do
  EGL_PLATFORM=surfaceless LD_LIBRARY_PATH="$PWD/target/release:${LD_LIBRARY_PATH:-}" target/arrival "$percent"
done
```

## Measuring on an ARM phone

Use a Linux host with the project's NDK, Android platform tools and a connected test phone. Download the [0.9 APK](https://github.com/BlitzBiteYT/aster-planet/releases/tag/v0.9.0) and the [Stage 1 APK](https://github.com/BlitzBiteYT/aster-planet/releases/tag/v0.9.0-rework.1) into separate directories. Turn off screen recording and set `ANDROID_SERIAL` if multiple devices are connected.

```sh
mkdir -p target
tests/phone.sh /path/to/0.9/Aster.apk > target/phone-0.9.txt
tests/phone.sh /path/to/stage-1/Aster.apk > target/phone-stage-1.txt
```

To compare a local build, run `./build-apk.sh` and pass `target/apk/Aster.apk` to the same script.

The script extracts the phone's ABI from each APK and runs the native library with a small test executable in a temporary directory on the device. No APK installation or signing key is needed to profile an existing build. Review the model, GL driver and APK digest in the report. Repeat on a cool device and reverse run order to check thermal bias.

- Each quality starts a fresh process with a 1088 × 500 offscreen surface. A fixed 17 ms input keeps quality stable. Measured time uses the monotonic clock through GPU completion.
- Arrival is the first draw at the stop, the last walking step into the grove or the zoom to 49 m. It includes visible cell generation and any driver stalls on that draw. App startup and shader initialization are separate.
- The next 60 frames give median, 95th percentile and worst time. Peak RSS is the process high-water mark so far in KiB, including the driver and excluding any separately allocated GPU memory.
- Also repeat the [ten-minute field test](../../ROADMAP.md#next-field-test) in the app. The offscreen probe excludes Android composition, touch processing and display pacing. **ARM measurements are pending.** Keep the existing frame budget until measured on hardware.
