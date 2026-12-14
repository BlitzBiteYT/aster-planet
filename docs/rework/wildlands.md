# Wildlands • plan before construction

1. **New journeys.** On a fresh Android launch, draw an unvisited system and body from the offline universe. Keep a return from the background, a rotation and GL recovery on the same journey. Show the destination while preparing it. Commit the discovery only on arrival. Add a New planet action and keep the last journeys accessible in the Atlas.
2. **Terrain generation 2.** Preserve the original Aster and generator 1 recipes for saved worlds. Replace the common ring of peaks and fixed beach on new planets with a seeded continental field, warped ranges, plains, changing shorelines and climate variation. Constrain a small dry patch under the player. Keep terrain, walking, maps, weather and vegetation on one versioned recipe.
3. **Forest and grassland.** Sample a continuous forest field in spherical coordinates, with broad breaks and smaller clearings. Thin trees on steep or dry ground. Keep open ground between stands and cluster shrubs along edges. Leave the arrival clear. Use deterministic roots shared by collision and rendering.
4. **Silhouettes.** Mix several new branching and layered tree forms with existing biome species. Vary height separately from width, carry silhouettes into distant views and provide cheaper shrub and tree meshes for lower settings. Keep bushes passable.
5. **Verification.** Test cold launches, repeat visits and old saves, dry landings, forest clustering, clearings, model geometry, root stability and rendered views. Run the existing regression suite and build the two signed ARM APKs. Capture examples from the native renderer and document phone checks.

## What to explore

**Atlas → Worlds → New planet** picks another unused address. A fresh launch does the same. Use **Discoveries** to revisit a landing. The original tour is always accessible from **Visit Aster**. To find the examples below, visit Aster, open Worlds and step X east from zero. Keep Y at zero and choose the third planet. An address already visited in Stage 5 keeps its original name and landscape.

### Nimell and Anisa · X = 4 and 5

<img src="wildlands/woods.png" width="49%" alt="Layered umbrella crowns, spires and broadleaf trees beneath violet mountains"> <img src="wildlands/plains.png" width="49%" alt="An open plain in front of a fir stand with a berry bush in the foreground">

Walk into the taller grass at the woodland edge. The small shrubs have red berries and you can walk through them. The larger trunks stop you. Turn towards the hills to see the gaps between stands.

### Uruetha and Aneris · X = 2 and 8

<img src="wildlands/flight.png" width="49%" alt="A forest clearing from a low flight over Uruetha"> <img src="wildlands/palms.png" width="49%" alt="An opening between palm and broadleaf trees on Aneris">

Climb above the canopy and watch how the glades connect. The finer trees simplify with distance. Darker patches on the ground trace the larger forests after individual crowns disappear.

### Eshisa and Kiyx · X = 6 and 1

<img src="wildlands/coast.png" width="49%" alt="Grazers and golden grass beside a bay"> <img src="wildlands/basin.png" width="49%" alt="Isolated stands across pink dry hills">

The first landing looks across water. The second has pockets of woody plants in a much drier basin. These are native renderer captures at 1088 × 500 in clear weather.

## Implementation and checks

The [permanent address rules](stages-4-5.md#address-and-save-contract) still apply. The Android journal stores generator 1 and 2 recipes together. A fresh launch draws a new address before the first frame. On recreation Android resumes the journal instead. The Atlas records a discovery when its textures are ready. An unsupported journal remains read-only.

Generator 2 varies the continental shelf, orientation, fault spacing, summit heights and slope under the landing. The central patch stays dry and walkable. Temperature, aridity and geothermal activity vary independently of the terrain field. The eight starting climates describe the landing area. A single planet can contain several climates.

The tree sampler uses smooth noise on the sphere at three scales, approximately 205, 62 and 23 metres. The same field guides shrub density, the regional chart and local ground shading. A separate hash chooses species, width and height. The height multiplier ranges from 0.62 to 1.54. The collision controller reads the same roots at every detail setting. Shrubs share stone cells and range limits but carry their own model ID.

Reproduce the gallery after a release build with `(cd target && python3 ../tests/wildlands.py release/libaster.so --gallery)`. The test visits all eight arrival climates, verifies safe landings and compares repeat visits across generation versions. Rust tests use level ground to isolate forest clustering from altitude and shoreline effects. The Java journal test exercises repeated draws, an address collision and mixed-version save recovery.

On an ARM phone, verify a fresh launch twice, a return from the background, a rotation and an interrupted load. Revisit a named Stage 5 location after the update. Compare frame pacing at the edge of a dense stand on Near and Wide, then fly over it. The original authored river and hanging islands remain exclusive to Aster.
