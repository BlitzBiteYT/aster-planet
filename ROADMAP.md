# Aster roadmap

Aster is an offline planet explorer for Android. The goal is to pick a place from orbit, descend to the surface and find a landscape worth exploring. Keep the solid colors, readable silhouettes and continuous camera journey.

[Stage 1 APKs and install notes](https://github.com/BlitzBiteYT/aster-planet/releases/tag/v0.9.0-rework.1) · [0.9 Weather and Sky](https://github.com/BlitzBiteYT/aster-planet/releases/tag/v0.9.0) · [Engine history](PLAN.md) · [Contributor handoff](AGENTS.md)

## Stage 1 prerelease · Palm Strand

[Rework plan](rework.md) · [Native comparison frames and phone checks](docs/rework/README.md)

- Stage 0 preserves all seven 0.9 tour stops, the grove and the 49 m lagoon at two resolutions. Measure the baseline and current build on the same ARM phone before changing frame budgets.
- Stage 1 brings the selected light into orbit and adds faceted slopes, varied palms, turquoise water and three hanging islands. Check the sky gaps under the islands before adding falling water in stage 2.

## 0.9 · Weather and Sky

![Forked lightning over Palm Strand](docs/bolt.png)

The 0.9 prerelease adds automatic weather fronts, moving clouds and shadows, rain, lightning, delayed thunder and distance fog. The Sky control also lets players choose a fixed weather mode. Both Android variants retain their 0.8 signing certificates.

**Next milestone — 1.0 Waterways.** Trace a drainage path from a mountain to the lagoon. Test continuous flow across chunk boundaries and the handoff between terrain and the regional map before adding waterfalls.

## 0.8 · Wild Worlds

![The Sunward Isles from above](docs/aerial.png)

The 0.8 prerelease adds a seven-stop tour, six biome landscapes, background chunk preparation and distant tree silhouettes. It keeps both 0.7 Android package IDs.

## Next field test

- [ ] On Android compare Auto and Storm across the lagoon. Check lightning, delayed thunder, mute and pause/resume, and the Sky button in both orientations. Measure frame pacing during strikes and while moving through rain.

- [ ] On an ARM phone, run for ten minutes with screen recording off. Note device, refresh rate, temperature, FPS and resolution on Palm Strand, Pine Valley and Golden Savanna. Check the 16.67 ms target with frame timing data where available.
- [ ] Travel continuously through a forest, turn in place, then jump between destinations. Check for visible changes in tree shape, floating roots and slow frames on arrival.
- [ ] Descend from orbit at a new longitude and repeat the 49 m lagoon resolution test. Confirm the screen stays filled during quality changes.

## Planned releases

These milestones describe the proposed order. Timing depends on playtests and performance.

| Version | What players will notice | First engineering milestone |
| --- | --- | --- |
| **1.0 · Waterways** | Rivers feeding lakes, waterfalls, a livelier ocean and underwater views | Bake drainage and lake levels into terrain data. Follow one river across chunk boundaries and verify that it reaches the sea. |
| **1.1 · Wildlife** | Birds over the shore, fish in shallow water, insects and grazing herds | Add bounded animal groups tied to climate and time of day. Keep them continuous across streamed cells and simplify distant flocks. |
| **1.2 · Exploration** | Walking with collision, free flight, a compass, named places, bookmarks and photo mode | Save and restore a location using seed, version and camera pose. Test walking on steep ground and returning from orbit. |
| **1.3 · Settlements** | Villages, roads and regional architecture | Select buildable land near water. Connect two settlements with a stable road that survives unloading and revisiting. |

## Across every release

Keep the game playable offline and preserve deterministic generation. Compare the same viewpoints under full and reduced quality. Report host timings separately from Android measurements. Keep screenshots, tests, setup notes and the next known limitations in GitHub alongside the source.
