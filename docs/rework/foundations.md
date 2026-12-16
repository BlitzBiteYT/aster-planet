# Foundations · gameplay stages 6 and 7

## Plan before implementation

Build a playable offline expedition on the existing procedural planets. Use the newer gameplay sequence, with the bluff, hall, routes and world identity from [the environment storyboard](../../rework.md) as visual and interaction references. Keep free flight, random new discoveries, old visits and the camera tour available.

1. **Stage 6 · Expedition.** Start an expedition from the landing region. Add a touch stick, sprint, jump, swimming and an optional chase camera. Scan for a dry plot, actual trees, rocks and shrubs, wildlife and seeded expedition sites. Gather, salvage, craft equipment and eat. Make survival pressure optional. Ground movement, pickable objects, placement and plant clearance must agree at every graphics tier.
2. **Stage 7 · Founding.** Name a settlement and choose its colours. Preview the free hall, position it in the scene, snap or move freely, rotate and adjust its base. Show a precise rejection on invalid land. Confirm atomically, animate construction and allow undo. Connect a farm, mill and houses with roads. Support crossings, upgrades, worker jobs and a path from a camp to a spaceport. Keep growth visible from the ground and locate home from orbit.
3. **Continuity.** Keep structures, supplies, crew, harvested roots and preferences per visit. Migrate old journals on a validated copy. Resume a played world, visit another and return without regenerating the original. Freeze inactive economies. Limit construction to a local settlement on each planet for this version.
4. **Verification.** Exercise invalid and valid plots, costs, undo, growth, gathering, worker output, save recovery, travel and camera transitions. Render a short sequence using the game library. Run the existing renderer and Java suites, build signed Android packages and check signatures, manifests and published hashes. Record any untested phone behaviour.

The next stages own autonomous societies, diplomacy and conquest. This release should make the first independently productive settlement fun to build before the player needs those systems.

## Playing Foundations

Tap **Expedition** on any planet. Name your camp, select Jade, Ember or Iris and tap **Land**. The starting cargo covers a hall, a house, a farm, a lumber mill and five recruits. You can found a settlement on a planet with few trees.

<img src="foundations/01-blueprint.png" width="49%" alt="The free hall preview faces the player, with dotted corners on the beach"> <img src="foundations/02-village.png" width="49%" alt="The new hall with a lumber mill and crops on either side">

### Stage 6 · Field guide

- Steer with the left stick. Drag the scene to look, tap **Sprint** to run and **Jump** to leap. Enter the sea to swim. Pinch to return to flight. **Camp** switches perspective, recenters the view or brings you home.
- **Scan** searches for wood, stone, food, wildlife, salvage, landing supplies or a suitable plot. Tap the bearing to face the target again. Approach the light and use **Gather** within four metres. Survey the local grazers, look for a cache and explore a crystal cave, ruin or abandoned village near the initial landing.
- Trees yield wood, stones yield stone and iron, and bushes yield food and herbs. Regrowth takes 210, 420 and 75 seconds respectively on the active planet. Site rewards are finite. The field tools double harvest and extend reach to five metres. A survey lens expands resource scans from 80 to 150 metres.
- Open **Camp → Supplies** for crafting, food and optional survival. Sprinting and jumping spend energy. Hunger and harsh temperatures make recovery slower. Eat, rest near a campfire or craft a thermal suit. The expedition is nonlethal.

### Stage 7 · Settlement guide

1. **Build → Founding hall** selects a nearby plot. Tap or drag on the landscape, use **Turn** to rotate the structure and **View** to rotate the camera. The gold bar marks the entrance. **Grid** toggles one-metre snapping and **Raise / Lower** adjust the base by 25 cm. The dashed footprint is full size. A smaller model shows orientation.
2. **Place** rechecks land and stock immediately. Rejected plots cost nothing. The last plot can be undone for its materials if everyone still has a bed. Undoing the first hall before recruiting lets you try another site free. Clearing is reversible. A harvested tree follows its original regrowth timer even after undo.
3. Add a house, farm and lumber mill to reach Village. The hall has two beds and a house adds three. **Camp → Crew** recruits at two food per person. Use **+ Job** or **− Job** to assign up to three residents per plot. Unassigned residents speed construction. Try two on the farm, two at the mill and one at the hall for food, herbs, wood and stone.
4. Connect a road to the hall, then extend it to a workplace. The cursor advances after each route tile. Gaps up to 1.65 m connect and production doubles on the linked network. Bridge and dock sections reach ten metres. A dock needs both land and water. A linked dock adds crystal income to trade jobs.
5. Production runs every 12 seconds on the active planet. Upgrade a building twice or recolour it in Crew. Workshops make stone and iron, factories produce rare ore and universities produce crystals. Construct both a workshop and market for Town, then a factory, hospital and university for City. A government hall and monument make a Capital. The spaceport completes this version's progression.
6. **Camp → Orbit** centers the planet on your crest. **Atlas → Worlds** lists expeditions and offers a new planet. The active expedition resumes at launch. Free exploration still discovers fresh planets when the current visit has no expedition.

<img src="foundations/03-orbit.png" width="49%" alt="Amber hall marker on the globe"> <img src="foundations/landing-6.png" width="49%" alt="A settlement on a different seeded landscape">

These are native OpenGL captures at 1088 × 500. The Android interface is drawn separately.

## Scope and implementation notes

- One local settlement per visit, up to 96 plots and 20 residents. Build within 6.5 km of landing and 320 m of the hall. Construction uses solid plinths, stepped decks and an above-ground covered tunnel. Cave sites are surface vaults. Freeform excavation, underground networks, building interiors, interplanetary cargo and autonomous city AI are future work. Crews follow local work animations and assigned production rules.
- The new gameplay sequence shares the original environment plan's settlement and system themes. Version 2 systems use seed stream 6 with slot zero for the star colour and sky plane. Each slot changes the ringed satellite's position and size. The Atlas identifies the system colour. Old terrain, root streams and version 1 skies are preserved.
- The GL thread owns the game commands, collision, preview, worker simulation and snapshots. Journal format 2 retains the version 1 reader and extends each visit with a name, a bounded word stream and a map marker. The native payload stores stock, jobs, structures, site discoveries, timers and player preferences. Save boundaries omit transient previews and touch state. Unknown or malformed game payloads leave the atlas protected. Previous APK versions cannot read the new journal.
- The native library and renderer smoke tests run on Linux. The Android script compiles the activity and tests journal migration, interrupted saves, gestures, pacing and package layout. Run the [standard suite](../../README.md#test-and-build-on-linux-x86-64) and append `--gallery` to the Foundations test to check eleven additional landings.

### Android field checks still needed

- [ ] Verify simultaneous stick and look input, cancel, split touches, back, rotation and portrait placement on a small screen.
- [ ] Update a Wildlands install, start an expedition, leave during travel, reopen and verify the hall, crew, inventory and saved views.
- [ ] Check sound, construction near the water and a dense settlement during a ten-minute thermal run on an ARM handset.
