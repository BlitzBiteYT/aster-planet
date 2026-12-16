# Atlas Tablet · 0.9-atlas · build 17

Open **Atlas** in the top left. Choose **Golden Hour Finder** on the surface, then **Track ridge** to keep walking or **Fly at** to jump to the chosen view and light. The compass opens Map directly. **Stow** returns to play. You can also pull down from the header. Release a short pull to keep reading. Tap the ATLAS wordmark for the tablet finish, reduced motion and graphics settings.

## Motion preview

![Founder lifting the tablet, flipping it over, scanning for food and tracing a route on the landing map](tablet/motion.webp)

The first shot shows the native character animation. The second shows the Android controls with a fixed sunset background. Both use frames from the automated tests. Real device speed depends on the phone.

<img src="tablet/ridge.png" width="65%" alt="Golden Hour actions on the landscape wallpaper"> <img src="tablet/back.png" width="33%" alt="The camera, strap and clasp on the back of the tablet">

The menu images here come from the Android views rendered under Robolectric. The test supplies a fixed scene from the [Cinematic Worlds gallery](cinematic/golden.png), time, weather and scan responses for repeatable layouts. The three founder frames below come directly from the native renderer.

## 1. Pull out the tablet

<img src="tablet/tablet-idle.png" width="32%" alt="Founder at rest"> <img src="tablet/tablet-reach.png" width="32%" alt="Reaching for the tablet"> <img src="tablet/tablet-reading.png" width="32%" alt="Both hands on the tablet">

The founder shifts weight, turns toward the drawing hand and brings the other glove up to meet the case. Both wrists follow the same rigid frame. The head follows the screen as it settles. The normal draw takes 620 ms and stow takes 420 ms. Stowing early reverses the motion from the current pose. The close-up uses a window-resolution Android view with a shell, animated perspective, gloves and touch controls. Flip it with the two arrows in the header. Tap the back to return. The game keeps running while movement input is suspended.

## 2. Home and navigation

The dock keeps Home, Map, Scan, Camp and Log available as the content scrolls. An underline follows app changes while the page slides in from the selected direction. Another tap can interrupt that movement. Home shows local solar time, estimated temperature, the next sunrise or sunset, current weather and a 30-second forecast. Tap the bookmark to name this view. Explore, Worlds and Photo keep the original camera, designer and export tools available.

On Android 7 and later, Home requests a single scaled copy of the game surface when the tablet opens. The image stays in memory for this opening. The globe works on Android 6, on low power, when the surface copy fails and by choice in settings. The opening and closing sounds share ambience volume and audio focus.

## 3. Navigation and travel

<img src="tablet/globe.png" width="49%" alt="Atlas with the daylight globe"> <img src="tablet/near.png" width="49%" alt="A route from the founder to a berry bush">

Drag or pinch the globe and the north-up landing map. The map zooms around the pinch point. Tap the crosshair to return to the player. Tap a point or marker to see the route draw toward the destination, then choose **Track** or **Fly here**. The tracking chip shows relative direction, great-circle distance and bearing. Tap the chip to clear it. A bearing can cross water, cliffs and buildings. Saved views restore the original framing and time. Flying preserves the last safe landing.

The renderer supplies four RGB565 pixels per chart call. Offsets 0 and 8192 select the planet and the 96 m landing chart. Offset 16384 adds a 6 m inset around the player on demand. The landing chart covers the original landing region, while the globe covers the whole planet.

## 4. Scan and field guide

<img src="tablet/berry.png" width="49%" alt="A detected berry bush on the directional scanner"> <img src="tablet/build.png" width="49%" alt="Founding hall and available supplies during rain">

Scan for wood, stone, food or a dry plot. Start an expedition to search for salvage, wildlife and a supply cache. The radar sweeps toward the measured bearing and pulses once at the target. Track a result, inspect it on the map or face it while walking. The scanner uses the same roots, collected sites and lens range as the expedition. A preview records a field-guide entry without consuming the resource, awarding supplies or moving the camera. A dry signal still needs the normal footprint check.

## 5. Camp

Name a settlement, place a hall and use Build, Supplies and Crew to expand it. The camp report shows inventory, residents, available workers, progression goals and the gross output of staffed sites per 12-second production cycle. Output uses the simulation's own calculation, including completed upgrades and road links. Jobs, crafting, recruiting, placement and upgrades go through the existing expedition commands.

## 6. Log and light

Log keeps per-planet notes, milestones, first recorded visit dates, the field guide and a passport of recent discoveries. Choose **All discoveries** for the full travel list. The gallery indexes the last 12 successful photo exports across planets and filters them by current world. Cached thumbnails can be evicted. Full PNGs remain at the locations chosen in the system picker.

Golden Hour Finder scores 24 surrounding positions and 10 directions for each dry candidate. It checks slopes, water, the horizon and the sun direction. It can report that no dry ridge is nearby. Tracking leaves the clock alone. Flying sets the camera and local time to 06:29 or 17:31. Clouds and nearby objects can still obscure the sun.

## 7. Alerts and appearance

The Atlas dot marks low food or idle workers. Home highlights severe weather in the forecast. Camp links to a food scan or crew assignments and the open tablet reports construction completions. The glass responds to sunlight, rain, snow, ash and dust. Match the settlement banner or choose Jade, Ember or Iris per planet. The globe preference and reduced motion apply across planets. **ATLAS → Reduce motion** takes effect immediately. It skips the draw, flip, app transition, radar sweep and route animation. Android’s system animation preference is also checked on Android 8 and later.

## 8. Performance and persistence

The game targets 30 Hz behind Atlas. The dock, scan and route animations stop when they settle. Light and battery saver shorten the draw and flip and skip the dock, scan and route transitions. Auto uses a temporary lower budget and excludes these covered frames from normal adaptation. Manual overrides remain in force. Battery saver, heat and Light use a smaller globe and skip the inset, snapshot and extra glass effects. The tablet retains the current world's base charts and discards the inset on close.

The journal layout, generators, settlement payload and CRC recovery rules are unchanged. FieldLog stores notes, dates, flags, finish and tracked point by address in private preferences. Its optional image cache is separate. Existing visits without a recorded date show “Earlier visit” until revisited. The tablet pose, open page and previews stay transient.

## Reproducing the checks

Follow the [Linux build instructions](../../README.md#test-and-build-on-linux-x86-64). Run the optional layout test with a JDK and Maven 3.9 after building the release host library. Its first run downloads Robolectric, Android framework jars and test dependencies from Maven Central and Google.

```bash
cargo test --locked
cargo build --release --locked
(cd target && python3 ../tests/tablet.py release/libaster.so)
tests/tablet-ui/run.sh
./build-apk.sh
```

* The native check compares the three poses, verifies forecast samples and chart offsets, compares gameplay scan coordinates and checks that previews preserve the camera and saved expedition.
* FieldTest runs during the APK build and checks signed coordinates, globe projection, bearings at the dateline, waypoints and all four day lengths.
* TabletUiTest renders at 860 × 438, 640 × 320 and 320 × 680. It exercises map taps, app switching, the current camp shortcut, closing, stale scan replies, tracking and reopening. It writes images under target/tablet-ui. It supplies the scene directly because there is no running Android surface in this test. It also steps the animators through the lift, flip, interrupted transitions, scanner lock, waypoint trace, zoom, recenter and stow. The gesture check starts on the clock so empty header space works as well as buttons.

To recreate the preview, run the following after the host release build with FFmpeg and libwebp support. The result is `target/tablet-preview/motion.webp`.

```bash
ATLAS_REEL=1 tests/tablet-ui/run.sh
tests/tablet-ui/preview.sh
```

## Device checks still needed

1. On ARMv7 and ARM64, turn from portrait to landscape, suspend while opening, then resume. Try Back while flipped and stow during a scan. Check the live surface snapshot, gesture insets, audio focus, haptics and hand alignment.
2. Load an older expedition with named views. Assign a worker, export a PNG, add a note, visit another planet and return. Restart and verify the worker, pin, note, thumbnails and original photo.
3. Run the ten-minute frame test before and after repeated tablet use. Check Auto recovery, heat, frame pacing, Light, battery saver and that no borders appear around the game when stowing.
