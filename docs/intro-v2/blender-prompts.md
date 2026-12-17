# Blender production prompts

[Production plan](README.md) · [90-second storyboard](storyboard.md) · [Deck plans and systems](flagship.md)

Copy each block as a separate request. Start with ASTER-01. Attach the [Founder](../rework/crew/founder.png), [Atlas](../rework/tablet/ridge.png), [landscape](../rework/cinematic/golden.png) and [deck layouts](flagship.md). Give the fleet artist the approved flagship silhouette, material swatches and scale sheet. Give the character artist the Founder reference and station measurements.

## 1. ASTER-01 flagship

```text
Act as a senior 3D environment artist, hard-surface spacecraft designer and
technical game artist. Build a production-ready, fully explorable exploration
flagship in Blender for ASTER, an original Android planet exploration and
civilisation-building game.

The ship is ASTER-01, commanded by the Founder. It leads a civilian fleet,
takes a direct hit to the port propulsion assembly, crashes intact enough
for seven people to survive, becomes the player's headquarters, and eventually
flies again. Make the same hull recognisable from orbit, during re-entry,
beside a standing astronaut and from inside its bridge.

ART DIRECTION
Use stylized low-poly forms, deliberate bevels, clean silhouettes, layered
armour and readable functional mechanisms. The world has faceted mountains,
colourful biomes, stylized trees and cinematic sunsets. The Founder wears
ivory armour, an emerald scarf, a dark blue visor and gold insignia.
Avoid excessive realism, generic box-shaped ships, random greebles,
oversized weapons, busy surfaces and needless geometry. Establish a
hierarchy of large, medium and small shapes.

SCALE AND BLOCKOUT
Use real-world metric units. Target a length of 90 m, width of 32 m and
height of 18 m. Compare the height to 1.5 representative mature Aster trees.
Place a 1.8 m astronaut next to the ship and another in each deck study.
Keep dimensions adjustable at blockout. Maintain a long imposing silhouette.
Begin with the complete exterior silhouette and three connected deck plans.
Show cutaways and verify every room fits within the hull before detailing.
Use at least 2.8 m clear corridor width, 1.8 m doorway width, 2.5 m doorway
height and 3.2 m clear ceiling height. Provide stair access when power fails.

COLOUR PALETTE
Ivory armour          #E8E3D5
Dark titanium         #303B4B
Deep navy             #101C2B
Emerald green         #087F68
Gold trim             #D7A54A
Cyan illumination     #60E8FF
Emergency red         #FF493D

EXTERIOR
Create a long armoured central fuselage with a tapered bow, swept structural
wings, layered ivory ceramic plates, a raised panoramic bridge and four large
rear propulsion engines. Use exposed dark titanium supports, emerald hull
stripes, restrained metallic gold command markings, recessed cyan lights,
reinforced panoramic glass and legible ASTER-01 hull lettering.

Include separate engine turbine assemblies, retractable landing gear, a
functional side hangar, three accessible airlocks, an exterior boarding
ramp, an emergency route out, maintenance access panels, recessed ventilation,
antenna arrays, communications dishes, navigation lights, escape pod bays
and defensive turret hardpoints. Make mechanical connections plausible.
Give the damaged port engine its own attachment, separation pivot and
detached mesh so it can tear away during the skid.

INTERIOR
Build a physically connected walkable environment with working door openings,
corridors, stairs, a lift shaft and logically aligned deck connections.
Keep exterior windows and entrances aligned with the inside. Include
ivory wall panels, dark metallic floors, emerald stripes, recessed lights,
door indicators, visible supports, modular furniture, consoles and machinery.
Give each room a distinct identity and a gameplay function.

DECK 01 — COMMAND
Create a large panoramic bridge, central command chair, pilot and navigation
consoles, radar workstation, communications station, holographic planet
projection table, tactical planning room, Founder's cabin, officer quarters
and emergency controls. Allow room for seven animated characters, a
standing Founder at the window and camera movements around the group.

DECK 02 — HABITATION
Build a medical bay with treatment beds, crew quarters with identifiable
bunks, dining area, kitchen, research laboratory, equipment lockers, storage,
recreation area and observation windows.

DECK 03 — ENGINEERING
Build a cargo hangar with side doors and a rover bay, engineering workshop,
reactor chamber, power distribution room, fuel storage, engine maintenance
room, boarding ramp, exterior airlock and emergency exit.

THREE INTERCHANGEABLE CONFIGURATIONS
Pristine — fully operational armour, lighting, engines, glass and equipment.
Crashed — one destroyed or detached port propulsion assembly, a separated
wing section, torn hull plates, exposed framework, burn marks, shattered
bridge glazing, damaged panels, hanging cables, fallen furniture, broken
consoles, emergency illumination, hull breaches and partly collapsed passages.
Preserve a safe continuous route from the bridge via stairs to the medical
bay, workshop, cargo hold and at least one ground exit. Leave other damaged
compartments available for progressive reopening.
Restored — replacement armour, working engines, repaired equipment, normal
lighting and subtle repair markings.

Use identical origins, proportions, deck alignment and sockets across the
three configurations. Share unchanged geometry. Separate every repairable
assembly into swappable parts. Identify the system each damaged part belongs
to, including emergency power, doors, life support, workshop, communications,
lab, main reactor, hull, propulsion and navigation.

ANIMATION
Give sliding doors, airlocks, hangar doors, ramps, landing gear, engine
turbines, dishes, lift platforms, container lids, maintenance panels and
command chairs their own named objects and correct pivots. Supply reusable
actions for opening, closing, retracting, extending, rotating and activating
equipment. Demonstrate manual door operation during power failure.

ANDROID PERFORMANCE
Target the custom Rust and OpenGL ES 3.0 renderer. Aim for these triangle
budgets and report actual counts.
Exterior LOD0    35,000–50,000
Exterior LOD1    15,000–20,000
Exterior LOD2     4,000–7,000
Exterior LOD3       800–1,500
Major room        8,000–15,000 each

Separate rooms so invisible areas can be culled. Share materials, use vertex
colours, pack efficient UVs and keep texture atlases at 2048 × 2048 or
smaller. Separate emissive surfaces. Bake procedural Blender materials into
game-compatible maps. Reduce hidden geometry and subdivisions.

Create simplified collision meshes for the exterior, floors, walls, doors,
stairs and ceilings. Preserve functional openings and doorway clearances
in the collision geometry. Keep moving colliders attached to their parts.

NAMED EMPTY OBJECTS
Provide player spawn, six officer spawn points, cinematic camera positions,
engine exhaust origins, smoke, fire and electrical spark emitters, repair
interaction points, door controls, landing contacts, exterior entrances,
vehicle spawn positions and crew workstations.

BLENDER COLLECTIONS
ASTER_Exterior
ASTER_Bridge
ASTER_Habitation
ASTER_Engineering
ASTER_Doors
ASTER_Engines
ASTER_Damage
ASTER_Repairs
ASTER_Furniture
ASTER_Collision
ASTER_LOD
ASTER_Animations
ASTER_InteractionPoints
ASTER_VFX_Sockets

DELIVERABLES
Provide the editable .blend project, modular GLB exports, separate exterior
LOD meshes, separate interior rooms, simplified colliders, repair and damage
components, animation actions, materials, textures, top-down floor plans,
exterior renders from every major angle and interior previews.
Include triangle and material statistics and a manifest listing each object,
parent, socket, pivot, interaction, animation and component relationship.
Document export axes and scale. Apply appropriate transforms, preserve
animated pivots, check face normals and remove loose faces, overlapping
surfaces and Z-fighting. Reimport the GLBs into a clean scene and confirm
scale, alignment, access routes and animation playback.

The ship should feel like a believable mobile home players will grow
attached to and want to rebuild.
```

## 2. Enemy fleet

```text
Create an original hostile alien fleet in Blender for ASTER. Match the
stylized low-poly visual quality and scale of the supplied ASTER-01 reference.
The attackers belong to an unidentified advanced civilisation. Their ships
must read clearly while emerging from the shadow of a planet.

Use predatory angular forms, asymmetry, obsidian-black armour, dark metallic
purple surfaces, sharp geometric structures and luminous violet energy cores.
Distinguish them immediately from the friendly ivory and emerald fleet.

Build three classes at metric scale.
Interceptor — 12 m long, fast and agile.
Destroyer — 55 m long, heavily armed.
Dreadnought — 160 m long, an imposing command ship with a concentrated
beam weapon that can disable the flagship's port propulsion assembly.

Include animated charging mechanisms, rotating energy rings, recessed engines,
independently moving turrets and named projectile, beam and thruster sockets.
Provide a charge, fire and cooldown animation for the command weapon. Make
the firing direction readable from wide and close camera angles.

Deliver editable Blender sources, modular GLBs, four LODs per class,
shared materials, simplified collision geometry, damage pieces, named VFX
attachment points and a brief manifest of pivots and actions. Optimise for
Android OpenGL ES 3.0. Show a silhouette comparison with ASTER-01.
```

## 3. Friendly fleet

```text
Use the supplied ASTER-01 flagship as the primary design reference. Create
a coherent fleet of original friendly exploration spacecraft in Blender.
All ships share ivory ceramic armour, emerald stripes, restrained gold
identification marks, dark titanium structure and cyan propulsion.

Build four distinct classes at metric scale.
Survey shuttle — 15 m long.
Escort frigate — 35 m long.
Cargo transport — 50 m long.
Science vessel — 45 m long.

Give each an identifiable silhouette and purpose. Show a scale lineup beside
the 90 m flagship. The Founder remains aboard ASTER-01 throughout the attack.
Prepare the escort to absorb one shield strike and break apart on a second
hit. Separate the hull pieces around plausible structural seams.

Include modular destruction sections, engine emission sockets, shield origins,
navigation lights, escape pods, damaged variants and four optimised LODs
per class. Provide editable Blender files, game-ready GLBs, shared materials
and a list of component relationships and sockets. Target Android GLES 3.
```

## 4. Founder and surviving crew

```text
Create seven fully rigged stylized low-poly astronaut characters in Blender
for ASTER. Use the supplied Founder model as the visual reference. Use the
flagship blockout for scale, console heights, seating and camera clearances.

Preserve the Founder's ivory spacesuit, large reflective midnight-blue visor,
emerald scarf, gold chest insignia, dark gloves and brown boots. Refine
anatomical proportions, joint articulation, suit construction and materials.

Design six visually distinct surviving officers.
Kael, Chief Engineer — orange accessories and mechanical tools.
Mira, Medical Officer — white and turquoise accents.
Orion, Navigation Officer — blue accents.
Nova, Scientist — violet accents.
Rex, Security Officer — dark red armour accents.
Eli, Logistics Officer — yellow accents and utility packs.

Use a compatible shared humanoid skeleton and modular equipment. Animate
fingers, head turns and natural weight transfer. Match hands and feet to the
actual bridge controls and decks. Keep room for the Founder's Atlas Tablet.

Create named actions for idle breathing, walking, running, sitting, standing
up, operating computers, typing, looking through windows, pointing, saluting,
giving commands, reacting to danger, bracing for impact, stumbling, falling,
lying unconscious, regaining consciousness, helping another survivor,
repairing machinery, carrying supplies, using a handheld tablet, conversing
and sleeping. Include the Founder standing with hands behind his back,
grabbing the command console and recovering on the bridge floor. Show
the medical officer kneeling beside him.

Target 5,000–10,000 triangles per primary character. Include mobile LODs,
clean skin weights, consistent skeletons, named clips, root transforms,
contact markers and documented root motion. Deliver editable Blender files
and GLB exports. Verify the seven-person bridge scene and a walking,
sitting and tablet-use animation after reimport.
```
