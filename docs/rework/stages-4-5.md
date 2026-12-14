# Exploration and runtime planets

## Implementation plan

Keep the existing APK offline, preserve the seed 734 landing and tour, and keep the player in control while loading. Stage 4 needs the same surface data as Stage 5, so start with that shared dependency.

1. **World identity and terrain.** Wrap the baked starter and generated maps in one immutable planet. Give bodies permanent system/slot addresses and versioned, independently hashed streams. Use a bounded worker for the global preview and landing terrain. Stage texture rows on the GL thread, keeping the previous scene active until a complete set can replace it. Drop old chunks, textures and superseded requests.
2. **Ground and movement.** Share sampling across the terrain, scatter, plot queries and walking. Keep stable placements across quality levels. Use latitude bands with wrapped cell ownership, local tangent offsets and explicit polar tests. Sweep short walking steps against water, grade, trunks and stones. Slide along obstacles and keep a last valid pose per world. Preserve existing flight.
3. **Exploration interface.** Put the map, named bookmarks, destination list, orbital jump, light, weather and tour in a dismissible panel. Keep direct access to walking, flight and settings. Give photo mode a clear exit. Cancel gesture state on interruption, rotation and backgrounding.
4. **Persistence.** Separate immutable recipes from per-body discoveries, camera and player edits. Save only compact data. Validate a temporary snapshot and keep a backup before replacing the live file. Pin explored generator versions and reject unknown formats without rewriting them.
5. **Acceptance.** Replay seed 734 at both resolutions, switch A → B → A, cancel travel, cross the seam and test polar ownership. Exercise collision, rejected landings, named views, restart, interrupted saves, orientation and pinch reset. Check both signed APK variants. Keep construction and the settlement economy for Stage 6.

The first travel browser covers a two-dimensional grid of systems with a fixed universe seed. System summaries cost hashes only. The richer system identities and orbital simulation belong to Stage 7.
