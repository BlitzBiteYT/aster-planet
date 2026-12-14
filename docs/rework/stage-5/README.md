# A walk and two planet hops

Use the [current source](../../../README.md#test-and-build-on-linux-x86-64) for this route. The earlier Stage 3 release covers Aster alone. Each name below includes its system coordinates and the **one-based** planet number shown in the Atlas.

## Aster · (0, 0) · 1

Start at Palm Strand. Tap **Fly › Walk**, face south and walk towards the grove, steering around the trunks. Open **Atlas → Map → Save view** and name the spot. Climb into flight with a pinch. **Return to ground** takes you back to your last valid landing.

<img src="home-landing.png" width="49%" alt="Aster landing chart with the river, lagoon and volcanic islands"> <img src="home-globe.png" width="49%" alt="Aster global chart">

The regional chart on the left shows the terrain around the landing. The right chart covers the whole planet. Both are north up. Android overlays the heading, position and gold saved-view markers. Tap a chart to fly over the selected spot.

## Tirari · (0, 0) · 2

Open **Atlas → Worlds** and select **2 Tirari**. Look for the gold grass under the pale palms. The coastal peaks curve around the bay. Try **Explore → Orbit** to see the other continents.

![A pale palm grove beneath the violet sky on Tirari](other.png)

![Tirari and the amber moon from orbit](other-orbit.png)

## Kieaa · (1, 0) · 4

From system (0, 0), tap **X →** once and choose the fourth planet. Use **Explore → Photo** to hide the controls. Tap the scene once to bring them back.

![Teal fir trees on the slope above Kieaa’s bay](third.png)

## Back to the grove

Use **Worlds → Discoveries → Aster**. Open **Map** and tap the name you saved. Try this again after restarting. The two landing charts below show the same area in metres on Aster and Tirari.

<img src="home-landing.png" width="49%" alt="The starter archipelago"> <img src="other-landing.png" width="49%" alt="Tirari’s ring of peaks around a smaller bay">

The screenshots come from the Rust renderer on Mesa at 1088 × 500 with clear weather. The maps are the 256 × 128 chart data read by Android. Reproduce them by running [tests/travel.py](../../../tests/travel.py) from the target directory. The test also checks that the same planets render identically after their caches are discarded.

[Implementation plan and field checks](../stages-4-5.md) · [Back to Aster](../../../README.md)
