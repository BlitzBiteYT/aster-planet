# Aster · Atlas Tablet

**[Broken Formation V2 · The Fall of the Flagship](docs/intro-v2/README.md)** · [90-second storyboard](docs/intro-v2/storyboard.md) · [Flagship and crew](docs/intro-v2/flagship.md) · [Blender prompts](docs/intro-v2/blender-prompts.md)

This branch contains the V2 design plan. The game source below remains at Atlas Tablet build 17.

**Branch source · 0.9-atlas · build 17** · [Eight stages, gallery and device checks](docs/rework/atlas-tablet.md) · [Build locally](#test-and-build-on-linux-x86-64)

Tap **Atlas** to raise the tablet. Open **Golden Hour Finder** on the surface and choose **Track ridge** to walk there or **Fly at** to set the camera and clock for the shot. Tap **Stow** or pull down from the tablet header to put it away. [Watch the founder draw the tablet, scan for food and mark a route](docs/rework/atlas-tablet.md#motion-preview).

<img src="docs/rework/tablet/ridge.png" width="63%" alt="Android tablet layout with a sunset route"> <img src="docs/rework/tablet/tablet-reading.png" width="35%" alt="Founder holding the tablet on the beach">

| App | What to try |
| --- | --- |
| Home | Check the sky and light, bookmark the scene, use Photo or design a new world under Worlds. |
| Map | Rotate the globe, zoom into the landing region or mark a destination and follow its bearing. |
| Scan | Find resources, wildlife, salvage or a dry building site. |
| Camp | Check production, build, craft supplies and assign residents. |
| Log | Add a note, review discoveries or browse recent photos for this planet. |

## Previous download · Cinematic Worlds

The APK and checksum carried over from main are for build 16. To try the tablet, build this branch using the instructions below.

**[Download Aster.apk from main](https://github.com/BlitzBiteYT/aster-planet/raw/refs/heads/main/Aster.apk)** · [SHA-256](SHA256SUMS.txt) · [Cinematic Worlds prerelease](https://github.com/BlitzBiteYT/aster-planet/releases/tag/v0.9.0-cinematic)

**Version 0.9-cinematic · Build 16** includes Cinematic Worlds, Founder & Crew and the building mode crash fix. Requires Android 6+, ARMv7 or ARM64 and OpenGL ES 3.0.

- **First install** — Use Aster.apk above. It installs as `space.aster`.
- **Already have Aster or Preview?** Keep the old installation to protect your saves. The new Aster.apk uses a different test certificate from Founder & Crew. [Install the same game as Aster Performance](https://github.com/BlitzBiteYT/aster-planet/raw/refs/heads/android-builds/Aster-Performance.apk) alongside it. Each package has separate saves.
- **Already have Aster Performance?** Use the Performance download. It retains the package ID and signing certificate from build 13.

[See all six climates, camera controls and frame times](docs/rework/cinematic-worlds.md) · [Build this version](#test-and-build-on-linux-x86-64)

Open **Atlas → Worlds → Design a planet** to choose a temperature, terrain, vegetation, ocean level, atmosphere, day length and weather. Try a cold mountain world at night or a hot desert under a sandstorm. Leave the seed blank for a new address.

<img src="docs/rework/cinematic/golden.png" width="49%" alt="Copper sunset between the hanging springs at the bay"> <img src="docs/rework/cinematic/strike.png" width="49%" alt="Lightning reflected across the same bay during a night storm">

Try **Atlas → Explore → Find a vista** for a nearby overlook. **Cinematic flight** hides the controls and glides forward until you touch the screen. Use **Photo** to frame and save a shot.

## Founder & Crew

**[Previous Founder & Crew APKs and gameplay clip](https://github.com/BlitzBiteYT/aster-planet/releases/tag/v0.9.0-crew)** · [Character plan and screenshots](docs/rework/crew.md)

Start an expedition to see the new founder in third person. While on foot, choose **Camp → Inspect founder** and drag to turn the camera. To watch a resident, open **Camp → Crew** and tap **View** next to a staffed building. Move the stick to return. Saved expeditions keep their camera choice.

<img src="docs/rework/crew/founder.png" width="49%" alt="Founder with an ivory helmet, blue visor and windblown jade scarf"> <img src="docs/rework/crew/basket.png" width="49%" alt="A grower carrying a basket in the farm plot">

## Foundations

**[Get the Stage 6–7 APKs and gameplay preview](https://github.com/BlitzBiteYT/aster-planet/releases/tag/v0.9.0-foundations)** · [Gameplay plan and field guide](docs/rework/foundations.md)

Start an **Expedition** to name your settlement, explore, gather, craft and build. Tap **Build** for the free hall. Add a house, farm and lumber mill, then open **Camp → Crew** to recruit your first five residents. Return to orbit to see the settlement marker.

<img src="docs/rework/foundations/02-village.png" width="64%" alt="A new village with a hall, farm, lumber mill and workers">

Aster runs offline. The older Founder & Crew downloads above update the matching Foundations apps.

Choose **Atlas → Explore → Sunrise** for first light. Wind now moves through grass and tree crowns, the shoreline darkens with each wave, and Wildlands planets have more color variations.

<img src="docs/rework/atmosphere/orbit-sunrise.png" width="49%" alt="First light along the rim of Aster"> <img src="docs/rework/atmosphere/strand-sunset.png" width="49%" alt="Sunset reflected at Palm Strand">

**[Performance update and measurements](docs/rework/performance.md)** · [Atmosphere gallery](docs/rework/atmosphere.md) · [Wildlands plan and gallery](docs/rework/wildlands.md) · [Build this version](#test-and-build-on-linux-x86-64) · [Previous Stage 5 APKs](https://github.com/BlitzBiteYT/aster-planet/releases/tag/v0.9.0-rework.5)

## First trip

1. A launch resumes your active expedition. Without one, a fresh launch picks an unvisited address. Rotating your phone or resuming the app keeps you on the current world. For another roll, choose **Atlas → Worlds → New planet**.
2. Tap **Fly › Walk** to land. Walk through the low berry bushes and steer around trunks and stones. Pinch to climb into flight. Choose **Atlas → Map → Return to ground** to recover your last safe spot.
3. Tap **Save view** on the Map tab and name the spot. Find past worlds under **Atlas → Worlds → Discoveries**, newest discoveries first. Each keeps its own views, camera and last safe landing. The regular and Preview apps have separate saves.
4. Choose **Atlas → Worlds → Visit Aster** for the original islands. **Atlas → Explore** has the tour, river stops, photo mode, clock and sky controls. Stage 5 planets you already visited retain their old terrain, vegetation and names.

<img src="docs/rework/stage-3/estuary-100.png" width="49%" alt="River mouth and a lodge on the bank"> <img src="docs/rework/stage-3/valley-100.png" width="49%" alt="River draining from the mountain">

[Rework plan](rework.md) · [Roadmap](ROADMAP.md) · [Contributor handoff](AGENTS.md) · [Engine history](PLAN.md)

## Graphics settings

Tap the **ATLAS** wordmark on the tablet, then **Graphics, controls & sound**. The same screen offers tablet finishes, wallpaper and reduced motion.

Choose **Auto**, **Light**, **Balanced**, **High** or **Ultra**. Auto starts at High and adjusts to frame times. Ultra starts at native resolution with the widest range. To see the new geometry up close on a slower device, keep **Plants & rocks** on **Detailed** and try a shorter **Loading distance** or a lower **Resolution**.

| Loading distance | Trees and wildlife groups | Stones | Close grass | Tall tufts |
| --- | ---: | ---: | ---: | ---: |
| Near | 160 m | 30 m | 7 m | 20 m |
| Medium | 255 m | 40 m | 10 m | 27 m |
| Far | 360 m | 48 m | 13 m | 34 m |
| Wide | 640 m | 82 m | 18 m | 51 m |

Distances are outer limits. Trees simplify with distance and ground cover fades with altitude. Terrain, the river and major landmarks remain visible beyond those limits. Override resolution (55%, 70%, 85% or native), model detail, reflections, shadows and weather detail independently. Select **Preset** on any row to follow quality again. Auto responds to missed frames during fast movement. Stop for half a second and it starts restoring detail when frame times allow. For reduced resolutions, try **Upscaling → Sharp + smooth**. Linear is the default.

**Frame limit** offers 60 fps, 30 fps, **30 when idle** after 1.5 seconds without input, and **Battery saver**. Menus, Photo, system power saving and elevated device temperatures can also cap rendering at 30 fps. Settings persist between sessions. **Restore defaults** resets all choices, including sound.

## Weather and sound

Open **Atlas → Explore** and tap **Sky** to cycle through Auto, Clear, Clouds, Rain, Storm, Fog, Calm, Snow, Blizzard, Sandstorm, Volcanic ash, After rain and Light rain. Auto moves a front through the bay every 90 seconds. On designed planets, Auto follows the chosen weather and temperature. Calm follows the same front without lightning or thunder. To keep the storm and remove flashes and thunder, turn **Lightning & thunder** off. Switching tour stops resets the clock and preserves the weather mode.

Listen for surf at the strand, rushing water near the channel, birds in the trees and chimes near lodges and ice. Turn to hear water move across the stereo field. **Ambience** controls the landscape. **Weather volume** controls rain and thunder. **Music** toggles the score at dawn, dusk and in orbit. Footsteps change between grass, rock, snow and sand. All follow Android media volume.

<img src="docs/cloudy.png" width="49%" alt="Moving clouds over Palm Strand"> <img src="docs/rain.png" width="49%" alt="Rain crossing the bay">

<img src="docs/bolt.png" width="49%" alt="Lightning over the lagoon"> <img src="docs/fog.png" width="49%" alt="Fog veiling the foothills">

The sky, cloud shadows and overhead map sample a moving seeded cloud texture. The cloud deck and screen-space rain are visual approximations. Fog thickens with distance and settles in low areas. Rain and lightning fade out between 380 and 1,280 m clearance. Light weather detail skips the second cloud layer and moving cloud shadows and reduces rain from 1,152 to 512 streaks. The weather images above are from 0.9.

## Exploring the planet

| Control | Effect |
| --- | --- |
| Bottom left | Switch between walking and flying. Walk needs dry ground and a gentle slope. |
| Drag | Rotate the planet in orbit. Near the ground, drag horizontally to turn and vertically to move. |
| Pinch or spread | Ascend or descend between orbit and 2 m above the surface. Ascending leaves Walk. |
| Compass | Open Map and the list of saved views. |
| Atlas | Open the tablet. Tap the two arrows to flip it or Stow to put it away. |
| Atlas → Explore → Photo | Hide the controls. Hold the scene to open photo tools. Tap once to return. |
| Tap with two fingers | Show or hide altitude, FPS, internal resolution and p95/p99 frame times. |

### Taking a photo

Choose **Atlas → Explore → Photo**, then press and hold anywhere in the scene. Freeze time to pause weather and wind while you frame a shot. Hold again to pick a time of day, cycle the sky or save a PNG through the Android file picker. Leaving Photo restores the previous sky and graphics settings. The chosen time of day stays in the world.

Hold and choose **Lens, time & framing** for a live preview. Adjust time, sun direction, tilt, field of view, focus, exposure, warmth and bloom. Tap **Grade** to cycle looks or **Frame** to choose Native, 16:9, 21:9 or Square. **Done** closes the panel. Hold again to save.

**Save native PNG** uses the window resolution. **2×** and experimental **3×** render at two or three times the width and height, then downsample. The PNG contains the selected crop. Aster falls back to native rendering above 10.4 million internal pixels, beyond the device texture limit, on allocation failure, under thermal pressure or during power saving.

### Wild Worlds tour

Choose a stop under **Atlas → Explore → Aster**. Each is a location on the starter planet. You can leave the route at any time by walking or flying.

| Stop | What to look for |
| --- | --- |
| Palm Strand | Gliding rays between the hanging springs |
| Western Caldera | Drifting ribs of rock above the lakes |
| Pine Valley | Lantern moths and a mossy arch |
| Golden Savanna | Long-legged grazers passing a wind harp |
| Red Mesa | Floating sandstone shards and a flock circling the towers |
| Glacier Lake | Ice shelves, a warm spring and northern lights after dark |
| Ember Basin | Cinders rising through obsidian petals |

<img src="docs/rework/stage-3/pine-valley-100.png" width="49%" alt="Pine Valley"> <img src="docs/rework/stage-3/golden-savanna-100.png" width="49%" alt="Grazers in Golden Savanna">

<img src="docs/rework/stage-3/red-mesa-100.png" width="49%" alt="Red Mesa"> <img src="docs/rework/stage-3/glacier-lake-100.png" width="49%" alt="Glacier Lake">

![Ember Basin at sunset](docs/rework/stage-3/ember-basin-100.png)

### Inland grove

Turn around at the beach and drag vertically to walk inland. The tufts thin out near the tide line. Trees and boulders stay in the same places when you turn or return.

![Sunlit trees, rocks and two layers of grass behind the beach](docs/rework/stage-3/grove-100.png)

### Earlier views from 0.9 · Western caldera

The same viewpoint at sunset, twilight and night. The sun moves more slowly near the horizon.

![Sunset over the twin lakes](docs/lookout.png)

<img src="docs/afterglow.png" width="49%" alt="Twilight in the caldera"> <img src="docs/stars.png" width="49%" alt="Stars over the mountain pass">

### Earlier views from 0.9 · From the strand to the sky

<img src="docs/sunset.png" width="49%" alt="Late sun reflected at the shoreline"> <img src="docs/lagoon.png" width="49%" alt="Above the lagoon">

![Looking down on the starter islands](docs/aerial.png)

The landscape frames come from the native shaders on Mesa at 1088 × 500. Android draws the controls separately.

## Rendering

Rust owns generation, camera motion, the solar clock, geometry and rendering. The Android activity forwards gestures and manages the GL surface. Everything runs offline. Aster preserves the baked seed 734 landing. Other planets use a permanent system address and a saved generator version. A worker builds a 512 × 256 globe and a 512 × 512 landing field. A complete set of terrain, climate and cloud textures replaces the old world after incremental uploads. The private atlas stores discoveries, poses and player edits separately from the generated data.

- **Orbit** shades the globe and amber satellite with triangular facets. The starter globe uses a 2048 × 1024 global atlas, elevation and moisture data and a 512 × 512 ridge tile. The same 1024 × 1024 local elevation and slope field supplies the archipelago to the orbit and ground shaders. From 6× to 8× the regional map blends into a scale-matched overhead terrain mesh. Perspective and tilt follow after 12×. Android applies pinch changes in log space to smooth large input steps.
- **Terrain** uses nested world-space grids. The center spans 76 × 76 cells at about 4.88 m spacing. Outer rings double the spacing and join their parents along the boundary. Camera turns leave the underlying vertices in place. The reflection uses the same technique with 48 × 48 cells per level.
- **Color** comes from a shared shader palette for sand, grass, rock and snow. Triangle normals on cliffs blend back into broad slope normals with distance. Warm sun, blue skylight and moonlight give the mountains depth. The old [photo materials](assets/README.md) remain in the source archive for prior versions and are excluded from the app.
- **Water** combines a mirrored terrain draw, distorted reflections, sky light, glints, shallow color and a thin foam band. Reflections fade out between 115 and 240 m clearance. The sea is a flat surface with animated shading. The distant ocean, terrain shadows and atmosphere are approximations.
- **Climate** combines latitude, altitude and moisture with a local field of temperature, aridity and geothermal activity. New worlds use a 512 × 512 field with forest shading. Previously discovered worlds use their original 256 × 256 field. Designed landmarks in the starting islands showcase the biomes. Ice and lava use stylized shading on the sea-level plane.
- **Streaming** groups terrain samples and plant and rock placements into chunks of 16 × 16 cells per layer. A worker prepares an extra ring. The render thread fills missing visible chunks on jumps and evicts distant data. Latitude bands narrow towards the poles and share wrapped cell keys across the date line. An unchanged camera reuses instance buffers while the light and wind move.
- **Waterways** use a regional drainage solve with a fixed lake spill level. The ground, orbital map, roots and audio sample the same 151 cross-sections. Waterfalls have separate meshes and impact foam. Reflections can be disabled, rendered at half size for terrain, or include the hanging islands and falls. Underwater rendering is a host test only.
- **Surface detail** uses instanced trees, shrubs, cacti, rocks and grass. New forests include forked broadleaf trees, tall spires and layered umbrella crowns. Shrubs follow the stone loading distance. Close models have folded leaves, tiered crowns and irregular stone faces. Trees switch to five-triangle silhouettes at 80–110 m. Nine groups of wildlife and effects use fixed home cells and seeded loops. Distant flocks use three silhouettes. The landmarks and wildlife share a draw.
- **Performance** uses a base limit of 850,000 pixels for Auto through High. Light and Balanced use 65% and 85% of the capped dimensions. Auto evaluates 90 frames at a time against the selected 16.67 or 33.33 ms target. Manual settings take precedence. Ultra or a manual native resolution can exceed the base cap.
- **Presentation** keeps the Android window size stable during quality changes. Full quality renders directly. Lower settings use a reusable color and depth buffer followed by a linear blit to the entire window. This avoids a frame with a smaller viewport and black borders while Android resizes the surface.

Walking checks coastlines, riverbanks, slopes, trunks, rocks and lodge footprints. Flight lets you move through scenery. Tree silhouettes can change visibly on approach, and distant reflections can diverge from their silhouettes. The regional map and globe now follow the selected solar phase. The amber satellite is decorative. Mirrors omit foliage, wildlife and lodges. The floating islands have no collision. The FPS readout measures draw callbacks. A physical device is needed for frame pacing and sustained performance measurements.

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
(cd target && python3 ../tests/river.py release/libaster.so)
(cd target && python3 ../tests/settings.py release/libaster.so)
(cd target && python3 ../tests/travel.py release/libaster.so)
(cd target && python3 ../tests/wildlands.py release/libaster.so)
(cd target && python3 ../tests/atmosphere.py release/libaster.so)
(cd target && python3 ../tests/performance.py release/libaster.so)
(cd target && python3 ../tests/foundations.py release/libaster.so)
(cd target && python3 ../tests/crew.py release/libaster.so)
(cd target && python3 ../tests/cinematic.py release/libaster.so)
(cd target && python3 ../tests/tablet.py release/libaster.so)
./build-apk.sh
adb install -r target/apk/Aster.apk
```

Run `PERFORMANCE_PREVIEW=1 ./build-apk.sh` for the separate `space.aster.performance` package. The build signs with a local test key and runs tests/apk.sh. Keep target/apk/debug.p12 to install updates over a previous local build. If the previous key is unavailable, run `SIDE_BY_SIDE=1 ./build-apk.sh` to install `target/apk/Aster-preview.apk` as a separate app named Aster Preview. An update requires a matching package and certificate. For an x86_64 emulator, add the Rust target x86_64-linux-android and use `EMULATOR=1 ./build-apk.sh` to produce Aster-emulator.apk. Do not distribute the key or use it for store releases.

## Validation

The [tablet checks](docs/rework/atlas-tablet.md#reproducing-the-checks) include native pose and survey tests, a Java test for bearings, globe taps and sunlight times, and an optional Robolectric layout test. Run `tests/tablet-ui/run.sh` with Maven 3.9 after the host release build for layout captures and navigation checks.

The Rust tests cover deterministic seeds, landmarks, lighting phases, mesh bounds, navigation and resolution recovery. The Java tests exercise pinch convergence and cancellation at simulated 30, 60 and 90 Hz, journal recovery, named views, generator version guards, frame timing and thermal recovery. The portrait and wide EGL tests call the native entry points, check GL errors and compare rendered pixels for orbital reset, descent, framing, light levels and reflections at both quality settings. The APK checks cover signing, alignment, the launcher and both native libraries.

The presentation test holds the camera at 49 m and checks the whole frame at 85%, 70%, 55%, 65%, 75%, 85%, 95% and 100%. The landscape test walks inland twice and checks the canopy, beach rocks and moving blades.

The motion test projects the beach skyline into the camera after a 0.22-radian turn. On Mesa at 1088 × 500 the 95th percentile vertical error was 0.91 px over 461 columns clear of the foreground canopy and falls. Switching quality gave 0.00 px at matched internal resolution. The test also compares the rescaled frame with the original full-resolution image.

The Wild Worlds test checks all seven stops, returns after eviction, checks night glow and crosses streamed cells. The Rust tests include the longitude seam, cache bounds and stable placement across quality tiers.

The reference suite repeats nine fixed views after eviction at 100% and 55%. The bay suite checks noon, sunset and night in orbit and on the beach, reprojects the three silhouettes during a turn and follows the coast from 6× to 18×. See the [captured frames and phone profiling instructions](docs/rework/README.md).

The river suite checks waterfall alignment, the continuous map trace, returns from orbit, depth fade and fog at both resolutions. The settings suite switches presets, distances and meshes while stationary, cycles all mirror tiers at 49 m and checks flash, thunder and sound levels. On Android also verify saved preferences, audio focus and pause/resume.

The travel suite changes planets with a live GL context, compares repeated views and maps, cancels transfers, revisits both poles and the date line, and recreates the window in portrait during an upload. See [the device checklist](docs/rework/stages-4-5.md#android-field-checks) for the remaining phone tests.

The Wildlands test loads two generator versions at the same address and checks that a return trip reproduces the same forest and terrain. Add `--gallery` to check all eight arrival climates.

### Host measurements for 0.9

Run `(cd target && python3 ../tests/timing.py release/libaster.so)` for synchronized Mesa timings. These are medians over 20 warm frames at a 1088 × 500 window. They exclude initial chunk creation.

| 0.9 scene | Full | 55% |
| --- | ---: | ---: |
| Beach | 33.26 ms | 18.07 ms |
| Inland | 37.69 ms | 24.24 ms |
| Storm at the beach | 29.53 ms | 20.53 ms |

The storm sample measures steady rain before the flash. The weather suite checks cloud motion, moving rain, fog, flash brightness and the delayed thunder trigger at both quality levels.

The software renderer missed the 16.67 ms target. Sustained Android performance remains unmeasured. See the [field test](ROADMAP.md#next-field-test) for the device checklist.

To record the seven-stop tour with FFmpeg, use the release library from the build above. Add `--river` after the library path for the 20-second Ultra tour including the river.

```bash
python3 tests/tour.py target/release/libaster.so | ffmpeg -f rawvideo -pix_fmt rgba -s 1088x500 -framerate 24 -i pipe:0 -vf vflip -c:v libx264 -crf 16 -pix_fmt yuv420p -movflags faststart target/Aster-tour.mp4
```
