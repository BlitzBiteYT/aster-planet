# Foundations · gameplay stages 6 and 7

## Plan before implementation

Build a playable offline expedition on the existing procedural planets. Use the newer gameplay sequence, with the bluff, hall, routes and world identity from [the environment storyboard](../../rework.md) as visual and interaction references. Keep free flight, random new discoveries, old visits and the camera tour available.

1. **Stage 6 · Expedition.** Start an expedition from the landing region. Add a touch stick, sprint, jump, swimming and an optional chase camera. Scan for a dry plot, actual trees, rocks and shrubs, wildlife and seeded expedition sites. Gather, salvage, craft equipment and eat. Make survival pressure optional. Ground movement, pickable objects, placement and plant clearance must agree at every graphics tier.
2. **Stage 7 · Founding.** Name a settlement and choose its colours. Preview the free hall, position it in the scene, snap or move freely, rotate and adjust its base. Show a precise rejection on invalid land. Confirm atomically, animate construction and allow undo. Connect a farm, mill and houses with roads. Support crossings, upgrades, worker jobs and a path from a camp to a spaceport. Keep growth visible from the ground and locate home from orbit.
3. **Continuity.** Keep structures, supplies, crew, harvested roots and preferences per visit. Migrate old journals on a validated copy. Resume a played world, visit another and return without regenerating the original. Freeze inactive economies. Limit construction to a local settlement on each planet for this version.
4. **Verification.** Exercise invalid and valid plots, costs, undo, growth, gathering, worker output, save recovery, travel and camera transitions. Render a short sequence using the game library. Run the existing renderer and Java suites, build signed Android packages and check signatures, manifests and published hashes. Record any untested phone behaviour.

The next stages own autonomous societies, diplomacy and conquest. This release should make the first independently productive settlement fun to build before the player needs those systems.
