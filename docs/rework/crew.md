# Founder & Crew

## Implementation plan

Use the approved character sheet as the target for the four silhouettes and the six key poses. Retain the faceted, sunlit look of the settlement. The backpack and moving scarf should identify the founder even from behind.

1. **Silhouette and materials.** Replace the box figures with an articulated mesh kit. Build the ivory helmet around a recessed blue visor, inset ear discs, a diamond clasp, flexible joints, cuffed boots and gloves. Give the founder a jade scarf, leather pack, bedroll and bottle. Give the builder an ochre hard hat and tools, the grower a broad brim and basket, and the hauler a purple tunic and a two-handed load.
2. **Motion.** Drive the stride from actual ground displacement. Blend breathing, head turns, foot contact, opposite arm swing, sprint lean, takeoff, flight, landing, floating, swim strokes, scanning and gathering. Attach equipment to moving bones. Preserve first person and offer a closer view of the character.
3. **Crew.** Connect outfits and actions to real assignments. Stage work around the sites, with varied timing, grounded feet, kneeling construction, tending crops, lifting and carrying. Keep the existing population, production and save format.
4. **Mobile rendering.** Scale geometry by distance and quality. Keep poses independent of graphics settings, the render pass and the number of visible characters. Verify that photo freeze stops motion and that travel resets transient state.
5. **Acceptance.** Compare actual front, back, side and work poses to the concept. Check movement, equipment contact, work assignments and reduced detail in the native renderer. Run the Rust, Java and EGL suites. Verify both signed ARM packages and publish the tested source, gameplay clip and pinned APKs through the repository's prerelease process.

## In the game

Start an **Expedition** or resume a saved one. New founders start in third person. Existing expeditions keep their camera setting. Use **Camp → Use first person** or **Use third person** to switch. While on foot, choose **Camp → Inspect founder** and drag to see the gear from all sides. Moving the stick or tapping **Exit close-up** returns to play.

<img src="crew/founder.png" width="49%" alt="Front of the ivory helmet, blue visor and jade scarf"> <img src="crew/pack.png" width="49%" alt="The scarf blowing beside the bedroll, leather pack and bottle">

Walking and sprinting use the distance actually traveled. Run into an obstacle and the legs settle. Jumping lifts the knees and landing compresses the stance. Move into deeper water for alternating strokes, then release the stick to tread water. In first person, scan for supplies to bring up the handheld display.

<img src="crew/swim.png" width="49%" alt="Founder swimming in the lagoon"> <img src="crew/scanner.png" width="49%" alt="First-person view of the scanner in gloved hands">

## A walk around the village

Build the hall, a house, a farm and a lumber mill. Recruit residents in **Camp → Crew**, assign them to the hall, farm and mill, then tap **View** next to each staffed workplace. Drag to orbit its first worker. The camera follows the job while the founder stays in place.

| Assignment | Watch for |
| --- | --- |
| Hall or active construction | An ochre-clad builder kneels to work at a bench. |
| Completed farm | A grower in a broad hat bends down to harvest, then lifts a basket. |
| Completed lumber mill | A hauler in purple lifts a crate with both hands, turns, carries it and lowers it. |

<img src="crew/builder.png" width="49%" alt="Builder kneeling at a workbench"> <img src="crew/basket.png" width="49%" alt="Grower standing with a harvest basket">

<img src="crew/crate.png" width="49%" alt="Hauler walking with a slatted crate"> <img src="crew/hauler.png" width="49%" alt="Hauler bending to set the crate down">

Work cycles stay near each workplace. Reassignment moves the resident directly to the new site. These motions leave production, material costs and the expedition save layout unchanged. Three levels of model detail share the same motion.

## Capture and verification

The gallery and 24-second preview use the native OpenGL ES renderer on Linux with the Android controls hidden. The preview uses scripted inputs, cuts between locations and the game's ambient audio mixed from recorded levels. After the release build, reproduce the gallery and silent footage from the repository root.

```sh
cd target
python3 ../tests/crew.py release/libaster.so
python3 ../tests/crew_tour.py release/libaster.so | ffmpeg -f rawvideo -pix_fmt rgba -s 1280x720 -framerate 24 -i pipe:0 -vf vflip -c:v libx264 -crf 16 -pix_fmt yuv420p crew-silent.mp4
```

Build 15 passed 49 Rust tests, 16 EGL checks, Java input, journal and pacing tests, plus signing, alignment and library checks for both APKs. Check the following on an Android phone before promoting this prerelease.

- Upgrade a Foundations save in each package, check the camera choice and make a round trip to orbit.
- Rotate the screen in each close-up, drag around a worker and use the stick to resume walking. Check that the founder stays at the original spot.
- Inspect foot contact on slopes, equipment while turning, scanner framing in portrait and water transitions.
- Compare frame times at the 20-resident limit on Light and Ultra. Verify touch response and sound after a sustained session.
