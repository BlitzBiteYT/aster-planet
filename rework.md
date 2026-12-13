# Aster • From Palm Strand to a star empire

**Design and implementation proposal** · [Aster 0.9 baseline](https://github.com/BlitzBiteYT/aster-planet/tree/9678d19deaf7be21754da0b9f0ce45fcb81ff4f5) · Android · Rust and OpenGL ES 3.0

Start with a place the player wants to come home to. From Palm Strand they can see a waterfall pouring from a floating island. Following it inland reveals a village. Above the lagoon, an empty bluff has room for a hall. Hours later the player can pick out that same bluff from the lights of their harbor as they leave for another world.

The chosen direction is **faceted low-poly fantasy, comfortable exploration, inhabited and wild landscapes, player construction and planetary conquest**. Push visual quality as far as the device allows. Keep offline play and continuous descent. The names, progression rules and numbers below are prototype choices. The stages describe future work.

## Storyboard • One journey in six shots

![Six low-poly concept frames showing orbit, Palm Strand, a river village, building on a bluff, a harbor town and a crystal world](docs/rework-storyboard.png)

Read each row left to right. These are concept frames. For landscape phones, extend the sides of each shot and keep the central landmark clear of controls. The sketches below show framing and interaction.

```text
01  Choose a coast         02  Land on Palm Strand
+-----------------------+  +-----------------------+
|  *    .----.     o    |  |  palm   <>  <>    <>  |
|      / ~ /\ \         |  |   |     : /\ :    :   |
|     |  ~ x   |        |  |   |     /    \        |
|      \______/     *   |  |  _|___/~~~~~~~~~~~~~~ |
+-----------------------+  +-----------------------+

03  Follow the river       04  Place a home
+-----------------------+  +-----------------------+
| /\    <____>    /\    |  |      /\    lagoon     |
| ||      ||    ^^^^    |  | ~~~~~~~~~~~~~~~~~~~~~ |
| ||    __||__  village |  |    /\   +   /\        |
|    __/ ~~~  \___      |  |   |__|     :..:   [v] |
+-----------------------+  +-----------------------+

05  Recognize the town     06  Start a new chapter
+-----------------------+  +-----------------------+
|  <>     /\     .      |  |     .-(@)-.       *   |
|   ^^^  /  \     ^^^   |  |  /\        /--\       |
|  ^^^^==road====dock   |  | /  \  |>  /    \  /\  |
| _________|~~~~~/>~~~  |  | ~~~~~~|~~~~~~~~~~~~~~ |
+-----------------------+  +-----------------------+
```

| Shot | What the player does | What changes in the scene |
|---|---|---|
| 01 | Rotate toward a crescent of turquoise and pinch in. | The moon slips past the limb. A quiet chord gives way to wind as the coast resolves. |
| 02 | Pause at eye level. Turn toward the descending ribbons of water. | A wave darkens the sand and recedes. The palm casts a broad moving shadow. A distant waterfall stays audible between waves. |
| 03 | Walk upstream under the canopy. | Leaves briefly hide the village. The river bends and reveals a warm roof above the bank. A bell carries across the water. |
| 04 | Look back across the bay, place a hall and preview a second building. | A cyan footprint settles onto the grass. Confirming raises the timber frame, unfolds a pennant and sounds two wooden taps. |
| 05 | Rise over the same coast at dusk. | Lamps come on along the path to the dock. The volcano still dominates the skyline. A sail traces the new trade route. |
| 06 | Travel to a neighboring moon and plant the same pennant. | Violet arches replace the hanging islands. Wind hums through crystal. A familiar two-note theme plays on a different instrument. |

## Art direction • What stays consistent

- **Shape.** Give each vista one dominant silhouette, a middle-distance destination and a close object for scale. Use broad triangular planes on cliffs, folded leaves and tiered roofs. Keep the sky quiet behind landmarks. Keep terrain vertices fixed during camera turns.
- **Color.** Start Palm Strand with lagoon `#22BEB4`, sand `#F6CF84`, canopy `#80B94F`, shaded rock `#435871` and lit windows `#FFBC59`. Shift shadows toward blue at dusk. Save the strongest contrast for a path, doorway or shoreline. Give faction symbols distinct shapes as well as colors.
- **Light and motion.** Use soft contact shading under trees and foundations, broad cloud shadows and restrained moving highlights. Sync grass, flags, waves and wind audio to one local gust field. Keep the camera still when the player stops. Make bob, flashes, vibration and automatic camera moves optional.
- **Space.** Preserve a clear way from each landing to open ground. Cluster settlements along favorable routes. Reserve entire watersheds for wilderness. Leave the volcano, horizon and river mouth visible from the starter plot even after growth.

### Seven places worth returning to

| Existing stop | Landmark and living detail | Reason to explore or build |
|---|---|---|
| Palm Strand | Three floating springs, jade shallows, gliding rays and soft surf | Follow driftwood to a sheltered harbor site. Keep the public beach open. |
| Western Caldera | Twin mirrored lakes, levitating stone ribs and a low wind chord | Find the saddle where both lakes reflect sunset. Build an observatory there. |
| Pine Valley | Layered blue firs, lantern moths, mossy arches and muffled steps | Follow the moths to a hidden village. Connect its timber mill by a ridge path. |
| Golden Savanna | Broad amber grass waves, long-legged grazers and wind harps | Locate a crossing between migration routes. Place a caravan stop beside it. |
| Red Mesa | Three fluted towers, suspended red shards and echoing canyons | Discover a shaded pass. A bridge shortens the trip between two markets. |
| Glacier Lake | Translucent ice shelves, aurora ribbons and distant ice chimes | Track the warm spring by its plume. Build on stable rock above the thaw line. |
| Ember Basin | Slow glowing seams, obsidian petals and rising cinders | Survey cooled terraces for a kiln district. Keep glowing channels clear. |

## Delivery stages

Each stage ends with a playable check. Keep the existing tour available for comparison. This sequence folds the repository's Waterways, Wildlife, Exploration and Settlements milestones into a longer campaign.

### 0 · Establish the reference

Capture the seven tour stops, the inland grove and the 49 m lagoon view at 100% and 55%. Record seed, pose, clock, weather and device. Add reproducible captures with fixed time and weather before changing art. Preserve the 0.9 references separately.

**Pass when** a second capture returns to the same shoreline and tree roots after leaving the region. Record frame times, memory and first-arrival stalls on an ARM phone before setting budgets for additions.

### 1 · Finish one bay first

Use `src/palette.glsl`, `land.frag`, `planet.frag` and `sky.frag` to carry the same color families from orbit to shore. Prototype face normals from world-space triangle edges on cliffs, blending toward the existing broad normals at distance to avoid flicker. Vary crown shapes in `src/scatter.rs`. Anchor simplified contact shadows at roots. Add three separate floating rock meshes with recognizable undersides and test their silhouettes before adding water.

**Pass when** shots 01–02 work at noon, sunset and night. The same crescent survives the 6×–8× map transition and the tilt beyond 12×. Turning in place leaves the mountain still. The falls have clear space against the sky.

### 2 · Make the river lead somewhere

Start with one continuous channel from a mountain spring to the lagoon. In `src/world.rs`, compute drainage across the region before splitting into chunks. Fill unintended pits, retain designed lakes with explicit spill levels and share crossing heights at boundaries. Feed the same channel mask into terrain, the orbital map and placement checks. Then add hanging springs as separate meshes terminating in pools, a foam ribbon at each impact and a softer surf band near the mouth.

Use `src/surface.rs` and `mirror.rs` for water passes. Test a simple underwater tint and depth fade in a free-camera test before allowing diving. Drive mist and rain through `src/weather.rs`. Offer a calm weather cycle that excludes lightning and thunder while retaining the existing manual modes.

**Pass when** the player can follow a river across two chunk boundaries to the sea, fly away and find the same mouth from orbit. Check uphill flow, disconnected strips, mirrored edges and fog at both quality extremes.

### 3 · Bring the landscape to life

Apply the seven-stop table. Give each region one common motion and one rare encounter. Seed animal groups in stable home cells, with a single owner for each group across cell boundaries. Use simple loops for grazing, flocking and returning home. Replace distant flocks with a handful of silhouettes. Fade between shoreline, forest and settlement sound beds by distance. Pool nearby emitters, duck ambience under important cues and pause audio with Android.

**Pass when** a player can identify each region from an unlabeled still and navigate toward water by ear. Reversing direction at a cell edge never doubles a herd. Muting audio leaves visible navigation clues.

### 4 · Give the player a body and a map

Extend `src/lib.rs`, `android/Main.java` and `android/Zoom.java`. Keep drag and pinch for exploration. Add a Walk / Fly toggle, terrain slope limits, trunk and rock collision, gentle sliding at edges and a safe return to the last grounded pose. Provide bookmarks, names and a camera mode with hidden controls. Move time, weather and tour shortcuts into a collapsible tray while building so taps cannot change the sky or reset to orbit.

**Pass when** a player can walk from shore to bluff, fly over the ridge, save a view and return after restarting. Test gesture cancellation, portrait rotation and resume during a pinch.

### 5 · Separate the planet from the app

Today `build.rs` bakes seed 734. Both `src/render.rs` and `src/stream.rs` embed map data, and placement uses a compile-time seed. Changing the globe texture alone would leave trees and building tests on the previous world.

1. Introduce a runtime planet data object shared by generation, terrain sampling, scatter and GL uploads. First load the existing baked bytes through it. Retain 734 as the starter world and regression fixture.
2. Derive stable seeds from universe seed, system coordinates, body slot and generator version using a specified integer hash. Give terrain, climate, plants, villages and names independent streams. Keep permanent body IDs stable across software updates. Pin each explored body's generator version.
3. Generate cheap system summaries on demand. Prepare the selected planet's coarse maps on a worker, then refine around the destination. Upload on the GL thread in bounded batches. Tag jobs by body and generation request, discard stale results and keep the current scene until the destination is ready.
4. Replace stretched high-latitude placement with sphere-based cells and local tangent coordinates. Test longitude wrapping and shared edge ownership. Use the same surface queries for walking, plots and vegetation. Keep `src/heights.glsl`, `climate.glsl` and CPU decoding aligned.
5. Store the planet recipe and player changes separately. Use stable IDs, local position, orientation, owner, level and revision for each structure. Record cleared objects, roads and claims. Write a temporary snapshot, validate and atomically replace the prior save with a backup available. Preserve old generation rules or migrate a copy before upgrading.

**Pass when** switching A → B → A without rebuilding the app recovers the same heights, roots and bookmarks. Repeat near a pole and the longitude seam. Interrupt a save and recover the last complete state. Evict cached maps without losing discoveries.

### 6 · Build a settlement on the bluff

Generate a small existing village near fresh water and a separate buildable bluff. Reserve footprints and connecting paths before scattering plants. Begin with a free founding hall. Each hall supplies a limited number of crews. A connected mill unlocks timber construction, a bridge opens a second route and a dock enables trade. Let players relocate the first hall without cost while learning.

```text
Explore       [Map]                                [Build]
              horizon and play space remain clear
Build         [Back]    Hall   Home   Path   Dock
              [Rotate]  [Snap]  [Valid ✓]  [Place]
Invalid       [!] Too steep • move toward the shoreline
```

Project the touch ray onto terrain. Sample corners, edges and center. Reject flooded plots, excessive slope, occupied land, blocked entrances and reserved routes. Show a patterned outline and a specific reason. Recheck on confirmation, then commit footprint, cost and vegetation removal together. Use stepped foundations initially. Offer undo and restore displaced plants if the lot is empty. Batch repeated roofs and walls by kit. At distance, merge roofs into district silhouettes and then map lights.

**Pass when** shots 03–05 can be played in sequence. Build across a chunk seam, cancel a second placement, restart and return from orbit. Check that the road connects, the doorway works and a tree never regrows inside the hall.

### 7 · Make each solar system recognizable

Select a star, orbital layout, moons and shared sky signature first. For each body, combine landform, liquid, climate, fantastical phenomenon, flora structure, settlement culture and sound. Give each world one dominant visual rule. Let local elevation and moisture create regional variation within it.

| Example world | Recognizable from space | What discovery changes on foot |
|---|---|---|
| Sunward Isles | Jade crescents and cloud trails | Hanging springs feed valley villages. Harbors connect the islands. |
| Prism Tide | A violet moon against the rings of its parent | Resonant arches mark tidal crossings. Raised homes keep paths open at high tide. |
| Lantern Deep | Dark ocean with luminous spiral reefs | Giant floating lilies form moving gardens. Fixed reef anchors support docks. |
| Brass Orchard | Ochre ribbons around a fractured equator | Wind bends metallic trees into tunnels. Build sheltered terraces behind stone fins. |

Reject incompatible combinations such as ordinary timber villages on airless rock. Allow untouched bodies, isolated villages and mature capitals. For colonizable worlds, guarantee a viable first site and a reachable route to essential materials. Compare neighboring worlds' silhouettes, traversal and building constraints. Reroll near-duplicates deterministically with a bounded retry count and a compatible fallback. Track visited discoveries only. Keep inactive systems as summaries.

**Pass when** a fixed sample of 100 systems regenerates in different visit orders with identical body IDs and recipes. Review a contact sheet for repeated coastlines and landmarks. Play three worlds that require different settlement choices. Complete shot 06 and return home.

### 8 · Grow from towns to an empire

Use an offline campaign for the first prototype. Keep exploration available throughout. The proposed conquest model uses control of regional seats and supply routes. Direct combat can be designed separately.

- **Found.** Name the first hall and choose a crest. Show it on sails, boundary stones and the orbital map. A survey reveals nearby seats, existing rulers and neutral territory.
- **Connect.** Link towns to a capital by functioning roads or shipping lanes. A supplied harbor can support a skyport. The first skyport opens the system map and routes to other bodies.
- **Contest.** Offer treaty, trade or a declared campaign. Preview costs and likely outcomes. For a campaign, assign crews and supplies to a contested seat. Compare connected support with local resistance each campaign turn. Show progress and allow withdrawal. Pause campaign turns during free exploration.
- **Rule.** Prototype a three-seat planet. Hold its capital and at least one other supplied seat for two consecutive turns to gain control. Breaking supply resets the hold counter. Keep local homes and culture visible after transfer. Mark control with banners, route lights and a crest beside the planet.
- **Expand.** Found an outpost on an empty body or contest an inhabited one. Simulate distant holdings as a graph of seats, stocks and routes. Resolve turns once per saved turn ID. Reconstruct nearby towns from their saved changes on arrival.

**Pass when** a player can win a planet, lose a route, restore it, visit another system and return to the original hall. Reloading during a turn cannot duplicate income or ownership changes. Untouched wilderness remains accessible throughout.

## Graphics and comfort settings

Treat **Ultra** as the visual reference. Start Auto from a measured device profile. Allow manual ceilings and independent controls for resolution, shadows, reflections, foliage, weather, view distance and frame rate. These are proposed settings pending device tests.

| Preset | Lighting and water | Living detail |
|---|---|---|
| Ultra | Test native resolution above the current 850k pixel cap, soft near shadows, reflected landmark meshes and selective glow | Longest visible canopy, full cloud layers, dense grass and nearby animated residents |
| High | Current full-resolution budget, terrain reflections, contact shadows and cloud shadows | Full nearby vegetation and simplified distant districts |
| Balanced | Reduced reflection target, fewer cloud samples and shorter shadow range | Thin grass, group distant animals and reduce decorative particles |
| Light | Sky tint and shoreline foam, baked contact shading, single cloud layer | Coarse crowns, sparse tufts and static distant crowds |

Separate effect settings from the current 75% resolution threshold so reducing resolution does not switch every effect at once. Adapt one expensive pass at a time with a cooldown. Keep the fixed Android window and restore the active target after the mirror pass in `src/display.rs` and `src/surface.rs`. Preserve terrain, collision, ownership, construction previews and navigation cues on every tier.

Offer 60 and 30 fps targets with matching 16.67 and 33.33 ms budgets. Retune `Budget::tick` for the selected target. Keep text at display resolution, use large touch targets and provide independent sliders for music, ambience, weather and interface sounds.

## Release checklist

- [ ] Run `cargo test --locked` and `cargo build --release --locked`. Follow the [repository test instructions](https://github.com/BlitzBiteYT/aster-planet/blob/9678d19deaf7be21754da0b9f0ce45fcb81ff4f5/README.md#test-and-build-on-linux-x86-64) for the six EGL suites from `target` and APK checks when shipping code.
- [ ] Extend motion and presentation checks for the new silhouettes and full-window rendering at 49 m. Extend wild and weather checks for cell crossings, optional flashes, calm mode and changing quality.
- [ ] Add deterministic tests for drainage, planet switching, build validation, save migrations, supply cuts and repeated campaign turns. Test Android pause, audio focus loss and context recreation.
- [ ] Measure ten minutes per representative phone with recording off. Include the grove, storm, busy harbor and planet switch. Record frame-time median and 95th percentile, peak memory, temperature, resolution and stalls. Separate host results from hardware results. Publish preset recommendations only after measurement.

**First playable milestone.** Deliver Palm Strand through the river bend on seed 734. A player should be able to spot the hanging springs, find the river by sound, walk upstream and point out the bluff where they want to build. Use that route to judge whether the world feels inviting before scaling up production.
