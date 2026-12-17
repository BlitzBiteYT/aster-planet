# Aster prototype plan

1. Specify deterministic spherical terrain, gesture limits, frame budget, offscreen rendering and APK checks. Run before implementation and preserve the red state in Git.
2. Build a dependency-free Rust engine. Bake seeded terrain and clouds from 3D noise at build time. Use the same Rust renderer on Android and a headless EGL test surface.
3. Render one analytic globe per frame with ocean glints, land relief, polar snow, moving clouds, atmospheric scattering approximation and stars. Support drag, pinch and reset. Target orbit through regional views.
4. Keep Android responsible for surface lifecycle and gestures. Limit fill rate with a capped surface and adapt to slow frames. Target 16.67 ms on a 60 Hz display.
5. Run host and rendering tests, cross-compile ARM32 and ARM64, sign a prototype APK, inspect payload and verify signature. Measure on an entry-level Android phone if available. Keep desktop evidence separate.

## 0.2 • Close terrain

1. Capture identical 5× and 12× views on 0.1. Test local contrast at maximum zoom, repeatability, relief data and periodic detail before implementation.
2. Keep the existing seed, orbit composition and zoom range. Bake an elevation and moisture atlas alongside the color map. Generate a seamless ridged terrain tile and layer it at different scales in world coordinates.
3. Reconstruct beaches, shallow water, vegetation, rock and snow from elevation. Light slopes from their screen gradients and separate the moving cloud layer from its shadow. Fade in the extra work during zoom.
4. Keep one draw call and adaptive resolution. Compare matched renders, run the original tests and verify the Android update uses the previous signing certificate. Treat the reported 60–90 FPS as the 0.1 phone baseline.

## 0.3 • Surface descent

1. Test the extended pinch range, clearance, mesh bounds, depth buffer, transition and return to orbit. Capture the old renderer failing the new checks.
2. Keep the orbital path through 12×. Continue to 512× with a perspective camera that follows local elevation, tilts toward the horizon and ends at 2 m clearance. Use horizontal drag to turn and vertical drag to travel near ground.
3. Build a reusable indexed grid. Spread rows with distance to resolve the foreground, sample the existing elevation and ridge maps in the vertex shader and use depth testing for occlusion. Add local relief, a sky, atmospheric distance fade and ocean shading.
4. Target 16.67 ms with bounded geometry, two surface draws and adaptive resolution. Inspect the actual frames, test both ARM builds and check the signing certificate before publishing. Verify on-device performance separately.

## 0.4 • Material and lighting overhaul

1. Save the current camera views. Test near-field texture contrast, lighting range, stability on reset, and complete GPU mip chains before changing the renderer.
2. Replace repeated noise as the main ground material with tileable CC0 scans. Use grass and stones, gravel and fractured rock, with normal maps. Store offline ETC2 mipmaps so the phone does no texture decoding or downloading.
3. Blend by slope, elevation and moisture. Add warm low sunlight, cool skylight, sediment and snow, perspective haze, illuminated cloud edges, water reflections and ripples. Revisit orbital lighting and the atmospheric limb.
4. Keep the mesh and resolution fallback. Check the same views plus the ocean, ice and reduced settings, build the signed ARM update, compare certificates and verify the private GitHub download. Measure FPS separately on hardware.

## 0.5 • The Sunward Isles

The supplied landscape comparisons establish the visual direction. Use original procedural terrain with tall volcanic summits, strongly separated light and shadow, gold beaches, green benches, deep blue lagoons, foam and mirrored peaks. Keep the playable globe.

1. Specify terrain and lighting tests before implementation. Capture real GLES frames in a wide viewport, including day, sunset, twilight and night. Replace the old requirement for noisy foreground contrast with checks for legible regions, reflected terrain and celestial lighting. Keep the existing camera, depth, navigation, performance fallback and APK checks.
2. Generate an island chain around the starting coordinates with seeded ridgelines and natural channels. Carry the geography through the atlas and surface mesh. Strengthen relief elsewhere, narrow the wide camera and concentrate triangles on visible terrain.
3. Replace dominant scanned color tiles with slope and height palettes, light-facing ridges and cool valley haze. Use a mirrored terrain pass for near-water reflections, wave distortion and a thin animated foam line.
4. Add a shared solar clock, glowing sun, stars, twilight and night. Tap for lighting presets, keep pinch, drag and double-tap, provide a quick scenic landing and make telemetry optional.
5. Inspect landscape and portrait results. Validate reduced settings and the signed Android upgrade. Target the existing frame budget with bounded geometry, cheaper surface shading and a reduced reflection target. Report actual device limits separately.

## 0.6 • Steady terrain and solid colors

The playtest shows a doubled coastline during the first pinch sequence, shape changes while looking across the water and a sharp change in exposure when descending at night. Use the reported steady 60 FPS off camera as context. Ignore recording overhead.

1. Reproduce turns in a wide EGL viewport. Project the original skyline into the rotated camera and measure errors. Check nighttime land visibility, close-up color variation, and the slide from map to terrain. Check geometry across the resolution fallback.
2. Anchor terrain samples to world coordinates. Use nested square grids stitched to the next coarser spacing and the same geometry for reflections. Keep the main mesh independent of adaptive pixel resolution.
3. Match scale through the handover, start 3D before the island fills the screen and share lighting with the regional map. Retain the actual clock on ascent and give night a readable blue palette.
4. Use solid stylized colors for sand, grass, rock, snow and water. Separate colors through lighting and silhouettes. Remove the photo material uploads. Inspect motion and stills, verify the APK update and publish the build.

## 0.7 • Living shores

1. Reproduce the failed presentation in the 0.6 recording. At 49 m the picture briefly fills only about 82% and 79% of each dimension (0.42 s and 2.82 s), consistent with 85→70 and 70→55 resolution changes. Exercise both drops and recovery on a fixed EGL surface and check every edge.
2. Keep the Android window at its layout-dependent pixel cap. Draw reduced frames into a reusable color/depth target, restore it after reflections, and scale to the entire window in the same GL frame. Keep the 100% path direct and report the actual internal resolution.
3. Scatter seeded, faceted trees, boulders and wind-blown grass in world space. Sample the terrain under each cluster, vary silhouettes and colors, keep water clear and preserve sightlines across the starting bay. Use solid colors under the existing solar clock.
4. Target 16.67 ms. Bound instance counts, reject distant and off-screen work, trim grass under load, and skip detail at altitude. Compare visual captures and render costs on Mesa, run the Rust, Java, EGL and APK checks and build both Android ABIs. Verify sustained 60 FPS separately on a phone.

## 0.8 • Wild Worlds

1. Give the planet a seeded climate field driven by latitude, elevation and moisture. Blend regional climates across the starting islands. Add tropical palms, evergreen forests, golden savanna, red sandstone mesas, an alpine ice basin and volcanic lava. Keep the shared solid palette across the regional map, terrain and objects.
2. Stream world-space chunks of terrain samples and vegetation around the player. Generate the next ring on a worker, bound the cache and queues, and generate missing visible cells immediately on jumps. Preserve the continuous terrain rings and full-window presentation from 0.7.
3. Batch instanced meshes by species, cull outside the camera, simplify distant trees to silhouettes and scale back distant detail with the existing 16.67 ms controller. Use the same seed for the world and placement. Add a long-press tour so each landscape is easy to visit.
4. Test deterministic regeneration, cache limits, travel, biome contrast, skyline stability, light, resolution changes and both APK variants. Compare host timing to 0.7 and leave sustained Android performance for device testing.
5. Verify signing continuity, publish a tagged GitHub prerelease with pinned downloads on android-builds and update the roadmap and contributor handoff on main.

## 0.9 • Weather and Sky

1. Bake a seamless seeded cloud field. Move it over the map, sky and terrain with a shared clock, and use local weather fronts for changing rain, fog and thunderstorms.
2. Keep the solid palette. Shade cloud banks with daylight and sunset colors, project cloud shadows, attenuate ground fog by distance and altitude, and light the landscape during lightning. Add delayed procedural thunder on Android.
3. Offer automatic weather and manual presets without changing the camera or solar controls. Keep precipitation in one bounded draw, reduce detail at 75% quality and preserve the 16.67 ms target.
4. Check transitions, cloud motion, rain, fog, lightning and altitude alongside existing regression tests. Compare host timing, verify both APK signatures, publish pinned downloads and update the GitHub roadmap. Confirm sustained FPS separately on hardware.

## Palm Strand • Rework stages 0 and 1

1. Freeze seed 734, Clear weather and each stop's solar preset. Record the native camera state and capture nine views per quality, then replay after leaving each region. Preserve the original 0.9 pixels in [the comparison gallery](docs/rework/README.md).
2. Keep the same terrain and projection. Shade cliff faces from world-space triangles, blend to broad normals at distance and bring the selected solar phase and shared sea colors through the orbital view.
3. Reshape palm fronds, vary crowns per root and keep the contact patch at the base. Put three floating islands in one static buffer, including their undersides, crystals and groves.
4. Verify the silhouettes in motion, clear sky beneath them, the map handover and the tilt. Keep the existing adaptive budget while ARM timing, peak memory and first arrivals await device measurement. Follow [stage 2](rework.md) for drainage and waterfalls.

## Waterfalls and wildlife • Rework stages 2 and 3

1. Solve drainage before terrain baking. Interpolate the same 10 m rows in map, terrain, placement and sound code. Preserve a level lake, downhill flow and the foamy lagoon impacts. Keep underwater depth testing in the host renderer.
2. Use stable home cells and a shared clock for nearby creatures, rare visitors and distant silhouettes. Keep hand-placed landmarks on the starter islands. Add layered ambience with directional surf and falls, independent rain volume, focus handling and ducking during thunder.
3. Build denser near meshes, preserve distant silhouettes and expose independent range, model, mirror, shadow, cloud and resolution settings. Check replay after quality changes, including the 49 m hover. Keep camera precision when stationary.
4. Compare the [current gallery](docs/rework/stage-3/README.md) with the previous versions. Field-test ARM frame pacing, touch targets, audio and settings persistence before recommending a device profile.

## Planet Atlas • Rework stages 4 and 5

1. [Plan shared terrain and travel](docs/rework/stages-4-5.md) before changing the controller. Preserve Aster’s baked entrance and route. Bind each chunk worker to its planet and keep the previous world live through the last upload.
2. Use that surface for walking, safe returns and the landing chart. Fold the time, weather and destination controls into the Atlas. Keep the original flight gestures.
3. Generate other worlds from signed system coordinates and a planet slot. Save the recipe version, named views, last position, safe landing and edit records in a recoverable journal. Compare the [rendered landings and maps](docs/rework/stage-5/README.md) after eviction.
4. Recreate the GL surface in portrait during travel. Check physical controls, memory and long frame times on Android. Continue with the first playable settlement in [Stage 6](rework.md).

## Wildlands • Environment follow-up

1. Preserve generator 1 for saved visits and Aster. Draw unused addresses for new journeys and commit only completed discoveries.
2. Shape generator 2 landings with independent fields for coast, relief and climate. Use a spherical forest field to distribute stands, open patches and passable shrubs. Add three tree forms and two mesh tiers for each new model.
3. Follow the [Wildlands plan, captures and acceptance checks](docs/rework/wildlands.md) before changing the next terrain recipe.

## Foundations · Gameplay stages 6 and 7

1. [Plan, controls and scope](docs/rework/foundations.md). Keep expeditions optional and persist them separately for each visit.
2. Share resource roots, cleared lots and height tests between simulation, walking and rendering. Keep the real camera pose independent from the chase and placement views.
3. Build a free hall, connect workplaces to it and assign residents. Draw the crest in orbit, restore the game before the walking pose and preserve the previous format reader.
4. Verify 100 system signatures, growth, rejected plots, production, save recovery and planet round trips. Follow the Android field checklist before promoting the prerelease.

## Founder & Crew

1. Follow the [approved character direction and capture guide](docs/rework/crew.md). Share articulated limbs and helmet geometry across the founder, builders, growers and haulers.
2. Blend the founder’s steps using distance traveled. Keep work cycles on the expedition clock and resolve each camera subject from the same pose as the renderer.
3. Restore the selected perspective from the existing journal. Keep orbit angles, watch targets and pose blends transient.
4. Verify camera exit, frozen frames, geometry budgets, jobs, swimming and both signed APKs. Check sustained performance on hardware before promoting the prerelease.

## Atlas Tablet

1. Share the founder's articulated grip with the physical prop. Keep the interactive close-up at window resolution.
2. Group navigation, surveying, settlement management and the journal under a five-app dock. Preserve the planet designer, camera and photo tools.
3. Reuse native terrain, solar, weather, harvest and worker calculations. Keep discovery previews independent of camera movement and resource collection.
4. Follow the [eight-stage implementation and verification guide](docs/rework/atlas-tablet.md). Keep the old journal readable and check UI transitions on hardware before release.

## Broken Formation V2 · Planned

Follow the [complete production plan](docs/intro-v2/README.md) for the 90-second opening aboard ASTER-01, the explorable wreck, six surviving officers and restoration through liftoff. Begin with the [Blender asset briefs](docs/intro-v2/blender-prompts.md) and validate access through all three decks before final modelling.
