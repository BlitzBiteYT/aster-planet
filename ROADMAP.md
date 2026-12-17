# Aster roadmap

Aster is an offline planet explorer for Android. The goal is to pick a place from orbit, descend to the surface and find a landscape worth exploring. Keep the solid colors, readable silhouettes and continuous camera journey.

[Stage 1 APKs and install notes](https://github.com/BlitzBiteYT/aster-planet/releases/tag/v0.9.0-rework.1) · [0.9 Weather and Sky](https://github.com/BlitzBiteYT/aster-planet/releases/tag/v0.9.0) · [Engine history](PLAN.md) · [Contributor handoff](AGENTS.md)

## Planned · Broken Formation V2

[The Fall of the Flagship in twelve stages](docs/intro-v2/README.md#twelve-implementation-stages) follows the Founder from a fleet ambush to the bridge of the crashed flagship. The player directs six officers, explores three decks and repairs ASTER-01 for flight.

## Current source · Atlas Tablet

[Eight stages, controls, screenshots and field checks](docs/rework/atlas-tablet.md)

- Verify the pull-out, flip, stow, sound and live wallpaper on Android hardware. Check battery saver and Auto recovery during a ten-minute expedition.
- Open saves from Cinematic Worlds. Mark a location, record a discovery, take a photo and return after a planet swap. Check persistence after a restart and gallery behavior when Android clears the cache.

## Cinematic Worlds

[Nine stages, gallery, measurements and device checks](docs/rework/cinematic-worlds.md)

- Measure sustained frame times during storms, dusk flights and settlement visits on both Android architectures. Check the transition from Auto to lower detail as the phone heats up.
- Test the planet designer and Photo panel in portrait and landscape. Check saved crops in the system picker and listen for thunder, footsteps and audio focus recovery.

## Founder & Crew

[Character models, actions and close-ups](docs/rework/crew.md)

- Check orbit framing on narrow screens, busy worksites and slopes. Measure frame times at the 20-resident limit on both Android architectures.
- Use the existing lift, carry and set-down poses for future deliveries between buildings. The current cycles stay near the assigned site.

## Foundations

[Expedition and construction guide](docs/rework/foundations.md)

- Test simultaneous touch controls, save migration and long sessions on both Android variants.
- Extend local crew jobs into independent citizens, delivery routes and district planning.
- Connect the first spaceports to interplanetary trade before adding diplomacy or conquest.

## Performance

[Seven stages, measurements and field checks](docs/rework/performance.md)

- Compare the same route on ARM hardware before tuning Auto thresholds or changing render distances.
- Check idle recovery, sustained heat, transitions along the shore and the Android Photo save flow.
- Revisit the three low-contrast off-tour views identified by the seeded survey.

## Atmosphere

[Lighting, materials and native captures](docs/rework/atmosphere.md)

- Compare sunrise and sunset from the same saved view. Check the transition from the orbital rim to ground haze.
- Profile storm gusts in dense woodland and shoreline detail on ARM hardware.

## Wildlands

[Environment plan and native gallery](docs/rework/wildlands.md)

- Start each new session on an unexplored world. Return to earlier discoveries and saved views through the Atlas.
- Look for mixed forests separated by grasslands. New climate maps carry forest shading above the individual tree cutoff.
- Verify cold launch, interrupted generation, memory use and dense forest performance on ARM hardware before tuning loading distances.

## Stage 5 prerelease · Planet Atlas

[Planet Atlas gallery](docs/rework/stage-5/README.md) · [Plan and validation](docs/rework/stages-4-5.md)

- Walk on dry slopes, switch to flight, restore a safe landing and save named views. Use the Atlas to see the planet or landing region and choose a destination.
- Visit four planets per system, follow discoveries back to earlier worlds and resume at the last position on each. Only Aster has the original tour and watershed.
- Foundations adds the first playable hall, route tiles, worker jobs and local dock trade.

## Stage 3 prerelease · Waterfalls and wildlife

[Stage 3 APKs and install notes](https://github.com/BlitzBiteYT/aster-planet/releases/tag/v0.9.0-rework.3)

[Waterfalls and wildlife gallery](docs/rework/stage-3/README.md) · [Controls and quality settings](README.md#graphics-settings)

- Follow the spring through a lake to Palm Strand. The hanging falls land in three foam pools. The same river is visible on the regional map.
- Revisit all seven stops for wildlife, local landmarks and directional water sounds. Compare close mesh detail, four loading distances and five quality modes.
- Diving remains a rendering experiment. The river lodges are scenery until settlement gameplay arrives.

## Stage 1 prerelease · Palm Strand

[Rework plan](rework.md) · [Native comparison frames and phone checks](docs/rework/README.md)

- Stage 0 preserves all seven 0.9 tour stops, the grove and the 49 m lagoon at two resolutions. Measure the baseline and current build on the same ARM phone before changing frame budgets.
- Stage 1 brings the selected light into orbit and adds faceted slopes, varied palms, turquoise water and three hanging islands.

## 0.9 · Weather and Sky

![Forked lightning over Palm Strand](docs/bolt.png)

The 0.9 prerelease adds automatic weather fronts, moving clouds and shadows, rain, lightning, delayed thunder and distance fog. The Sky control also lets players choose a fixed weather mode. Both Android variants retain their 0.8 signing certificates.

## 0.8 · Wild Worlds

![The Sunward Isles from above](docs/aerial.png)

The 0.8 prerelease adds a seven-stop tour, six biome landscapes, background chunk preparation and distant tree silhouettes. It keeps both 0.7 Android package IDs.

## Next field test

- [ ] Check Walk, photo mode and saved views on a physical ARM phone. Rotate and resume during a pinch, reopen on a different planet, then return to the saved Aster view. Measure peak memory during a cancelled transfer.
- [ ] Change loading distance, model detail and audio levels. Rotate, restart, check saved choices and restore defaults. Visit all three river stops.
- [ ] Turn toward and away from a waterfall with headphones. Check the left and right channels, thunder ducking, focus loss and pause. Confirm Calm retains rain with no flash or thunder.

- [ ] On Android compare Auto and Storm across the lagoon. Check lightning, delayed thunder, mute and pause/resume, and the Atlas sky selector in both orientations. Measure frame pacing during strikes and while moving through rain.

- [ ] On an ARM phone, run for ten minutes with screen recording off. Note device, refresh rate, temperature, FPS and resolution on Palm Strand, Pine Valley and Golden Savanna. Check the 16.67 ms target with frame timing data where available.
- [ ] Travel continuously through a forest, turn in place, then jump between destinations. Check for visible changes in tree shape, floating roots and slow frames on arrival.
- [ ] Descend from orbit at a new longitude and repeat the 49 m lagoon resolution test. Confirm the screen stays filled during quality changes.

## Planned releases

These are the original release targets. Stages 2 and 3 cover the first watershed and wildlife across seven regions on the starting planet. The remaining work includes wider procedural coverage and playable underwater exploration. Timing depends on playtests and performance.

| Version | What players will notice | First engineering milestone |
| --- | --- | --- |
| **1.0 · Waterways** | Rivers feeding lakes, waterfalls, a livelier ocean and underwater views | Bake drainage and lake levels into terrain data. Follow one river across chunk boundaries and verify that it reaches the sea. |
| **1.1 · Wildlife** | Birds over the shore, fish in shallow water, insects and grazing herds | Add bounded animal groups tied to climate and time of day. Keep them continuous across streamed cells and simplify distant flocks. |
| **1.2 · Exploration** | Walking with collision, free flight, a compass, named places, bookmarks and photo mode | Save and restore a location using seed, version and camera pose. Test walking on steep ground and returning from orbit. |
| **1.3 · Settlements** | Villages, roads and regional architecture | Select buildable land near water. Connect two settlements with a stable road that survives unloading and revisiting. |

## Across every release

Keep the game playable offline and preserve deterministic generation. Compare the same viewpoints under full and reduced quality. Report host timings separately from Android measurements. Keep screenshots, tests, setup notes and the next known limitations in GitHub alongside the source.
