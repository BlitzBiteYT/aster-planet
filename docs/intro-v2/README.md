# Broken Formation V2 · The Fall of the Flagship

**Design and production plan** for the `intro-video-v2` branch. The playable baseline is Atlas Tablet build 17. This plan describes the proposed remake. The branch does not yet include the V2 models, cinematic or gameplay systems.

[Storyboard and dialogue](storyboard.md) · [Ship, crew and progression](flagship.md) · [Blender prompts](blender-prompts.md) · [Twelve implementation stages](#twelve-implementation-stages)

## The opening

The original fleet is already travelling above the destination planet. The Founder commands **ASTER-01** from its bridge. His officers detect a growing formation of hostile ships. The audience sees the attackers emerge from shadow, charge their weapons and fire. The flagship takes the hit. The Founder, his crew and the player stay aboard the same ship all the way to the ground.

After the crash, the Founder wakes on the bridge with six surviving subordinates. The camera settles behind him. His first home is a damaged but habitable flagship with emergency power, supplies and three connected decks. The long-term goal is to **repair ASTER-01 and launch it again**.

## Start with the flagship

Use the [ASTER-01 master prompt](blender-prompts.md#1-aster-01-flagship) first. Attach the existing [Founder model reference](../rework/crew/founder.png), [Atlas reference](../rework/tablet/ridge.png) and [lighting reference](../rework/cinematic/golden.png). Use the flagship blockout to agree on the bridge, scale, access routes and camera clearance before detailing the fleet and crew.

| Founder | Aster at golden hour |
| --- | --- |
| ![Founder with ivory suit, emerald scarf and blue visor](../rework/crew/founder.png) | ![Aster coastline at sunset, an example of the lighting style](../rework/cinematic/golden.png) |

The proposed hull is 90 m long, 32 m wide and 18 m tall. The height target is about **1.5 mature trees**. Compare the hull against a representative full-grown Aster tree and a 1.8 m crew member before locking dimensions. Keep the same physical ship scale across planets, including treeless worlds. Keep the doors, corridors and stairs navigable.

## First play and planet choice

- On the first new game for an installation, choose a fresh planetary address and generate its actual globe and landing region. Carry the sky, climate, weather, lighting and landforms through the orbital view, descent, crash and first playable frame.
- Pick a landing corridor using the body seed. Check room for the ship, an approximately 150 m skid, the detached engine, exterior routes, usable exits and nearby resources. Reject submerged, cliff-bound or obstructed sites. If a candidate fails, try another before showing the opening. Keep the biome's character.
- Save the selected recipe, crash transform, damage, survivor roster, supplies, objective and safe bridge spawn before the first frame. Record first-play status for the installation separately from per-planet repair progress. Treat existing journals as returning players and preserve their saves.
- Play the opening automatically once. Skip and completion must reach the same bridge checkpoint. Pause on interruption. On process loss, recover the saved landing without replaying, changing planets or granting supplies twice.
- **Continue** resumes the current visit. **New adventure** selects an unvisited address and starts aboard the new wreck without automatically repeating the film. Different addresses can share a climate. Keep ordinary Atlas travel and prior visits available.
- Exercise Frozen, Cold, Temperate, Warm, Hot and Extreme climates. Adapt the impact to the surface with powder and ice, snow and branches, soil and leaves, sand and spray, ochre dust, or ash and embers. Keep trees and water effects specific to the site.

## Twelve implementation stages

All stages are planned. The first four establish the assets and their runtime behaviour. For each stage, keep the corresponding source, tests and review evidence together in version control.

| Stage | Deliverable | Review check |
| --- | --- | --- |
| 01 | **Blender import and materials.** Define export axes, metres, pivots, named sockets and a manifest. Convert GLB meshes, materials, skeletons and clips into data the Rust/GLES 3 renderer can use offline. | Round-trip a door, an emissive panel and an animated crew member. Check scale, normals, skinning and pivots. |
| 02 | **Flagship exterior, interior and collision.** Build the hull, three decks, stairs, airlocks, ramp and doorways. Separate the rooms for visibility and level of detail. | Walk from the bridge to the medical bay, workshop, cargo hold and surface with the lift disabled. Check exterior scale beside a tree. |
| 03 | **Friendly and enemy fleets.** Bring in escorts, transports, science vessels, interceptors, destroyers and the dreadnought. Give each a readable silhouette and fleet formation. | Identify both sides and the enemy command ship in a wide shot. Verify thrusters and weapon origins. |
| 04 | **Founder and subordinate animation.** Retarget the shared rig, station poses, gestures, damage reactions and recovery. | Seat crew at the consoles, turn the Founder toward the warning and stage seven characters on the bridge without clipping. |
| 05 | **Command bridge cinematic.** Block scenes 1–3, coordinate performances with the dialogue, radar contacts and amber alert. | Watch the transition from travelling fleet to bridge to detection. Confirm the player can tell who spotted the threat. |
| 06 | **Enemy reveal and combat.** Stage scenes 4–6, the weapon charge, incoming fire, shields, return fire, escort loss and port-engine strike. | Trace a shot from enemy weapon to impact. Check that the bridge reaction matches the exterior damage. |
| 07 | **Descent.** Animate the full flagship through plasma, debris, storm clouds and the reveal of the generated planet. | Match the damaged side and engine state across shots. Check the landscape against the playable world. |
| 08 | **Crash site.** Solve the approach, impact, skid, displaced vegetation, debris, detached engine and final hull pose. | Test all six climates. Reload each wreck and verify footprint, terrain clearance, entrance access and collision. |
| 09 | **Explorable wreck.** Add emergency lighting, manual overrides, containers, stations, sealed areas and working crew routes. Stage scenes 9–10. | Complete the camera handoff inside the bridge and walk to the ground. Skip must produce the same state. |
| 10 | **Six surviving officers.** Add roles, health, morale, working and resting schedules, conversations and assignments. | Count seven survivors including the Founder. Test pathfinding, reassignment and persistence across travel. |
| 11 | **Restoration and Atlas.** Implement diagnostics, the rotatable hologram, resource costs, crew tasks, ten repair phases and the eventual launch. | Restore systems one at a time, reload partway, check visible changes, then take off in the repaired ship. |
| 12 | **Polish and verification.** Finish music, sound, subtitles, lighting, camera transitions, reduced motion and flash options, saves and mobile optimisation. | Review the full 90-second cut, profile both quality extremes on Android, and exercise skip, pause, interruption, old saves and repeated adventures. |

## Engineering handoff

- The current renderer builds much of its geometry in code. Start with [build.rs](../../build.rs), [render.rs](../../src/render.rs) and [crew.rs](../../src/crew.rs). Preserve the existing Founder and Atlas interactions when introducing imported animation.
- Use [planet.rs](../../src/planet.rs), [travel.rs](../../src/travel.rs) and [Journal.java](../../android/Journal.java) for world identity and safe recovery. Keep immutable terrain recipes separate from wreck placement and repairs. Version any new save payload and test recovery from a backup.
- Align indoor collision, terrain, door state, settlement placement and crew navigation. Check [walk.rs](../../src/walk.rs), [foundations.rs](../../src/foundations.rs) and [expedition_save.rs](../../src/expedition_save.rs). Preserve the existing economy when adding water, electronics, medical supplies and repair kits.
- Extend [Atlas.java](../../android/Atlas.java) and [Expedition.java](../../android/Expedition.java) with the ship controls. Keep the simulation authoritative so a repeated UI action cannot spend supplies or award progress twice.
- Use the [existing test and build workflow](../../README.md#test-and-build-on-linux-x86-64). Add deterministic captures at the ten scene boundaries, an interior walkthrough and a repair/reload test. Measure device frame times, peak memory and thermal behaviour before release. Target a steady 30 fps cinematic with scalable particles, hidden-room culling, shared materials and exterior LODs.
