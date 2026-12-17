# ASTER-01 · The player's first headquarters

[Production plan](README.md) · [Story and dialogue](storyboard.md) · [Art briefs](blender-prompts.md)

## Ship profile

| Property | Design target |
| --- | --- |
| Role | Advanced civilian exploration flagship and mobile headquarters |
| Dimensions | 90 m long × 32 m wide × 18 m tall, with height checked against 1.5 mature trees |
| Access | Three connected decks, three functional entrances, boarding ramp and emergency egress |
| Propulsion | Four main engines, one torn free in the crash |
| Original complement | 24 aboard |
| Starting survivors | The Founder and six officers |

The ship should feel enormous when the player first walks outside. Anchor the silhouette with a tapered bow, raised panoramic bridge, swept structural wings and four recessed propulsion units. Use ivory ceramic armour over dark titanium, emerald identification stripes, gold command markings, cyan lighting and large ASTER-01 lettering. Retractable landing gear, hangar doors, maintenance panels, exposed joints, antennae and airlocks should suggest how the ship works.

## Three walkable decks

The layouts below show room adjacency, with the bow at the top. Validate each room inside the actual hull. Align the vertical connections during blockout. Stairs provide a route while the lift is offline.

### Deck 01 · Command

```text
                 BOW
  ┌─────────────────────────────────┐
  │ Panoramic bridge • command chair│
  ├────────────────┬────────────────┤
  │ Radar / comms  │ Navigation     │
  ├────────────────┴────────────────┤
  │ Holographic map / tactical room │
  ├────────────────┬────────────────┤
  │ Founder cabin  │Officer quarters│
  ├────────────────┴────────────────┤
  │ Stairs and lift                 │
  └─────────────────────────────────┘
```

Start on the bridge after the cinematic. Run diagnostics at the command chair. Use the map table to plan expeditions, identify distress signals and eventually set a route to another planet. Personal quarters provide rest and access to logs.

### Deck 02 · Habitation

```text
  ┌─────────────────────────────────┐
  │ Medical bay and treatment beds  │
  ├────────────────┬────────────────┤
  │ Crew quarters  │ Crew quarters  │
  ├────────────────┴────────────────┤
  │ Dining / kitchen / recreation   │
  ├────────────────┬────────────────┤
  │ Research lab   │ Storage        │
  ├────────────────┴────────────────┤
  │ Stairs and lift                 │
  └─────────────────────────────────┘
```

Treat injuries, rest, prepare food and store equipment. The medical bay has limited emergency power from the start. Bring research equipment back online to unlock technology. Observation windows preserve the view of the surrounding world.

### Deck 03 · Engineering

```text
  ┌─────────────────────────────────┐
  │ Cargo hangar / rover bay / ramp │
  ├────────────────┬────────────────┤
  │ Side airlock   │ Workshop       │
  ├────────────────┴────────────────┤
  │ Stairs / lift / reactor chamber │
  ├────────────────┬────────────────┤
  │ Fuel storage   │ Power control  │
  ├────────────────┴────────────────┤
  │ Engine room / emergency exit    │
  └─────────────────────────────────┘
                 STERN
```

Open crates, craft parts, inspect the rover and repair electrical panels. Maintain at least one safe route to the surface. Sliding doors switch to manual overrides on loss of power. Damage can seal optional sections until repaired. Keep the route between the bridge, medical bay, workshop, cargo hold and exterior available from the beginning.

## The six surviving officers

Names are provisional. The crew should visibly change what the player can accomplish on day one.

| Officer | Role | Starting contribution | Visual identifier |
| --- | --- | --- | --- |
| Kael | Chief Engineer | Repairs ship systems and coordinates engineering jobs | Orange trim and tools |
| Mira | Medical Officer | Treats injured survivors | White and turquoise |
| Orion | Navigation Officer | Maps the planet and marks destinations | Blue |
| Nova | Scientist | Researches technology | Violet |
| Rex | Security Officer | Scouts and protects expeditions | Dark red armour |
| Eli | Logistics Officer | Organises supplies and gathering | Yellow trim and utility packs |

Give each officer a bunk, health, morale, skill progression, a schedule, walking and working animations, idle conversations and assignable tasks. Let the crew move independently. A player returning from the surface should be able to see what has changed and who is doing the work. Schedule shifts around damaged doors and broken equipment.

## Starting resources and equipment

| Supply | Quantity |
| --- | ---: |
| Food | 40 |
| Water | 60 |
| Medical supplies | 12 |
| Metal | 50 |
| Electronics | 15 |
| Energy crystals | 8 |
| Repair kits | 5 |
| Emergency power | 25% |

Equip the Founder with the Atlas Tablet, a repair multitool, a resource scanner and basic construction tools. Keep emergency lighting, a functioning medical bay and limited crafting available. Park a damaged exploration rover in the hangar. These proposed quantities are starting balance values. Resolve how metal and energy crystals map to the existing iron and crystal inventory before implementing saves.

## Main objective · Restore ASTER-01

Make every repair visible. Replace damaged armour, close hull breaches, stop local sparking, reopen compartments and restore lights, screens and holograms as their systems return. Preserve the original origins and attachment points so replacement pieces line up with the wreck. Save both completed work and jobs in progress.

| Phase | Player objective | Result |
| --- | --- | --- |
| 01 | Assess the damage with Atlas | Identify system failures and open ship diagnostics. |
| 02 | Restore emergency power | Extend lighting and restore automatic doors beyond the initial emergency circuit. |
| 03 | Stabilise life support | Reopen crew quarters for sustained use. |
| 04 | Repair the workshop | Fabricate advanced parts and equipment. |
| 05 | Restore communications | Detect survivor distress signals and search for lost crew. |
| 06 | Repair the research laboratory | Research technology for advanced repairs. |
| 07 | Restore the main reactor | Bring the full electrical grid online. |
| 08 | Repair the hull and engines | Recover or replace the detached engine, seal breaches and prepare for flight. |
| 09 | Rebuild navigation | Plot interplanetary routes. |
| 10 | Launch the flagship | Lift the restored ASTER-01 out of its crash site and begin space exploration. |

Use the same engine positions and hull landmarks in the launch sequence as in the crash. The payoff is seeing the ship the player lived in and repaired rise under its own power.

## Atlas · Ship Management

Add a rotatable hologram of the flagship. Select a deck, damaged component or system to see the fault, required materials, available stock, assigned officer and progress. Pair condition colours with labels and symbols. The player can assign engineers, inspect cargo, move between decks on the map and review logs.

Example starting display, with provisional percentages for balancing.

```text
┌─────────────────────────────────────────┐
│ ATLAS                    ASTER-01       │
│                                         │
│ FLAGSHIP CONDITION                23%   │
│ █████░░░░░░░░░░░░░░░░                   │
│                                         │
│ Hull integrity        38%    DAMAGED    │
│ Main reactor           0%    OFFLINE    │
│ Emergency power       25%    LIMITED    │
│ Life support          67%    UNSTABLE   │
│ Communications         0%    OFFLINE    │
│ Navigation             8%    DAMAGED    │
│ Propulsion             0%    OFFLINE    │
│                                         │
│ SURVIVORS                      7 / 24   │
│                                         │
│ [ Diagnostics ] [ Crew ] [ Cargo ]      │
│ [ Repairs     ] [ Map  ] [ Logs  ]      │
└─────────────────────────────────────────┘
```

The initial emergency supply runs essential lights and medical equipment. It gives the player time to explore and organise the first repair. Keep the recovery path viable if supplies are scarce or an officer is injured. Validate that every critical resource can be obtained on every supported starting climate.
