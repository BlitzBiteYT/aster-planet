# Palm Strand renderer checks

## Stage 0 • 0.9 reference

These are native GLES frames of [the original renderer](https://github.com/BlitzBiteYT/aster-planet/tree/084ce00) on Mesa llvmpipe. Each image was checked against a build from before the host capture hook was added. Leave this directory of 0.9 frames intact when making new comparisons.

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

## Measuring on an ARM phone

Use a Linux host with the project's NDK, Android platform tools and a connected test phone. With screen recording off, run the same commands for the [0.9 APK](https://github.com/BlitzBiteYT/aster-planet/releases/tag/v0.9.0) and a new local build. Set `ANDROID_SERIAL` if multiple devices are connected.

```sh
./build-apk.sh
tests/phone.sh /path/to/0.9/Aster.apk > target/phone-0.9.txt
tests/phone.sh target/apk/Aster.apk > target/phone-current.txt
```

The script extracts the phone's ABI from each APK and runs the native library with a small test executable in a temporary directory on the device. No APK installation or signing key is needed to profile an existing build. Review the model, GL driver and APK digest in the report. Repeat on a cool device and reverse run order to check thermal bias.

- Each quality starts a fresh process with a 1088 × 500 offscreen surface. A fixed 17 ms input keeps quality stable. Measured time uses the monotonic clock through GPU completion.
- Arrival is the first draw at the stop, the last walking step into the grove or the zoom to 49 m. It includes visible cell generation and any driver stalls on that draw. App startup and shader initialization are separate.
- The next 60 frames give median, 95th percentile and worst time. Peak RSS is the process high-water mark so far in KiB, including the driver and excluding any separately allocated GPU memory.
- Also repeat the [ten-minute field test](../../ROADMAP.md#next-field-test) in the app. The offscreen probe excludes Android composition, touch processing and display pacing. **ARM measurements are pending.** Keep the existing frame budget until measured on hardware.
