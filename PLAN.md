# Aster prototype plan

1. Specify deterministic spherical terrain, gesture limits, frame budget, offscreen rendering and APK checks. Run before implementation and preserve the red state in Git.
2. Build a dependency-free Rust engine. Bake seeded terrain and clouds from 3D noise at build time. Use the same Rust renderer on Android and a headless EGL test surface.
3. Render one analytic globe per frame with ocean glints, land relief, polar snow, moving clouds, atmospheric scattering approximation and stars. Support drag, pinch and reset. Target orbit through regional views.
4. Keep Android responsible for surface lifecycle and gestures. Limit fill rate with a capped surface and adapt to slow frames. Target 16.67 ms on a 60 Hz display.
5. Run host and rendering tests, cross-compile ARM32 and ARM64, sign a prototype APK, inspect payload and verify signature. Measure on an entry-level Android phone if available. Keep desktop evidence separate.
