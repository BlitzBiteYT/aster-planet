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
