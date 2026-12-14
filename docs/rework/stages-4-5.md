# Exploration and runtime planets

## Implementation plan

Keep the existing APK offline, preserve the seed 734 landing and tour, and keep the player in control while loading. Stage 4 needs the same surface data as Stage 5, so start with that shared dependency.

1. **World identity and terrain.** Wrap the baked starter and generated maps in one immutable planet. Give bodies permanent system/slot addresses and versioned, independently hashed streams. Use a bounded worker for the global preview and landing terrain. Stage texture rows on the GL thread, keeping the previous scene active until a complete set can replace it. Drop old chunks, textures and superseded requests.
2. **Ground and movement.** Share sampling across the terrain, scatter, plot queries and walking. Keep stable placements across quality levels. Use latitude bands with wrapped cell ownership, local tangent offsets and explicit polar tests. Sweep short walking steps against water, grade, trunks and stones. Slide along obstacles and keep a last valid pose per world. Preserve existing flight.
3. **Exploration interface.** Put the map, named bookmarks, destination list, orbital jump, light, weather and tour in a dismissible panel. Keep direct access to walking, flight and settings. Give photo mode a clear exit. Cancel gesture state on interruption, rotation and backgrounding.
4. **Persistence.** Separate immutable recipes from per-body discoveries, camera and player edits. Save only compact data. Validate a temporary snapshot and keep a backup before replacing the live file. Pin explored generator versions and reject unknown formats without rewriting them.
5. **Acceptance.** Replay seed 734 at both resolutions, switch A → B → A, cancel travel, cross the seam and test polar ownership. Exercise collision, rejected landings, named views, restart, interrupted saves, orientation and pinch reset. Check both signed APK variants. Keep construction and the settlement economy for Stage 6.

The first travel browser covers a two-dimensional grid of systems with a fixed universe seed. System summaries cost hashes only. The richer system identities and orbital simulation belong to Stage 7.

## Implemented in 0.9-rework.5

The [playable route and gallery](stage-5/README.md) cover the opening planet and two generated destinations. The first launch opens in flight above Palm Strand. The lower-left switch shows the current mode first. Walking uses steps of at most 18 cm, rejects grades above 0.72 and slides along a blocking edge when there is room. The last valid walking pose is local to the planet. The controller queries the underlying roots even when the graphics settings hide a tree.

The map, compass and saved views use longitude, latitude and clockwise heading from north. A named view also saves zoom, solar phase and movement mode. A flying bookmark keeps the most recent safe landing. The landing chart covers 24.576 × 12.288 km at 96 m per pixel. Tap **Show planet** for the whole globe.

### Address and save contract

- Universe 734 uses signed 24-bit system coordinates. The UI numbers four worlds from 1 to 4. Internally the slot runs from 0 to 3. Aster is (0, 0, 0). The ID is `((x & 0xffffff) << 32) | ((y & 0xffffff) << 8) | slot`. Generator changes leave this ID intact.
- For generator 1, take the low 32 bits of `mix(mix(734 ^ id) ^ (version << 32) ^ stream)`. Each mix is a SplitMix64 step with wrapping addition of `0x9e3779b97f4a7c15`, then its standard xor-shift and multiply finalizer. [planet.rs](../../src/planet.rs) contains the constants and a regression vector for negative coordinates. Streams 0–5 cover terrain, climate and clouds, plant placement, reserved village generation, names and palette. Aster keeps 734 for streams 0–2.
- The worker builds a 512 × 256 globe and a 512 × 512 landing terrain field. Aster retains its 2048 × 1024 globe and 1024 × 1024 landing field. Only Aster has the authored islands, river, lodges and tour. Generated landings use six climate families and a shared coastal layout with seeded relief, plants, colours and wildlife.
- Body, version and request serial identify each job. On a trip, the GL thread uploads at most 256 KiB of source pixels and generates at most one mip chain per step. The old world stays bound until completion. A cold start and context recreation restore the active textures synchronously. Surface caches and worker results are specific to their planet.
- [Journal.java](../../android/Journal.java) stores recipes, discoveries, poses and named views in private storage. Each visit has a separate edit list for structures, cleared objects, roads and claims. The records round-trip now. Placement, applying edits to the scene and settlement simulation are Stage 6 work.
- Saves run on a single disk queue on bookmark changes, travel, pause and every 30 seconds. A length-limited snapshot with a CRC32 is synced and read back before a same-directory rename. A validated previous file is kept as a backup. The loader ignores unfinished temporary files and protects unknown formats or generator versions against overwrite. Future changes must keep the old rule set or migrate a validated copy. The regular and Preview apps keep independent saves.

## Automated checks

Run the [build and test commands](../../README.md#test-and-build-on-linux-x86-64). The walking tests follow the shore inland, navigate around trunks, take flight and recover the same grounded pose. The EGL travel test checks cancellation, replacement during uploads, an Aster round trip, chart equality, pole and seam replay, and a portrait context recreated during a partially uploaded return trip. The Java tests cover pinch cancellation, named views, edits, interrupted writes, fallback and refusal to overwrite an unknown version.

## Android field checks

- [ ] On each package, save a named view while walking. Travel elsewhere, leave the app, reopen and return to that view. Verify the camera, sun, mode and last safe landing.
- [ ] Rotate and background the app mid-pinch, including in Photo mode. Resume, lift both fingers and confirm that the next drag starts without a jump.
- [ ] Cancel one trip while generating, replace another while uploading and repeat on a low-memory ARM phone. Measure frame times, memory peaks and the delay until the first usable frame.
- [ ] Check audio focus, directional surf, the map buttons in portrait and landscape, and ten minutes of sustained flight. Host rendering results do not establish phone performance.
