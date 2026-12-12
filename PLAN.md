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
