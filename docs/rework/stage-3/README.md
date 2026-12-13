# Waterfalls and wildlife

These are frames from the native renderer on Linux with Mesa at 1088 × 500. They use seed 734, Clear weather and the initial sun angle of each stop. The fog comparison switches to Fog at the same pose. The images show the current terrain, wildlife and scenery. The [storyboard](../../rework-storyboard.png) also depicts future building and exploration features.

![Hanging springs at Palm Strand](palm-strand-100.png)

## Follow the water

Open **Settings** and scroll to **Explore the river**. The shortcuts place you along a single channel. The same watercourse feeds the regional map and the local terrain. Look for white water under the steepest slopes and the flag above the orange roof.

| River mouth | Spring lake |
| --- | --- |
| ![A lodge across the river mouth](estuary-100.png) | ![Foam on the stream coming down to Spring lake](lake-100.png) |
| [55% resolution](estuary-55.png) · [Same view in fog](mist-100.png) | [55% resolution](lake-55.png) |

![The valley, its upper falls and the outflow toward the sea](valley-100.png)

## Seven stops on the same planet

Hold one finger on the surface to cycle through the tour. Return to the beach and turn inland to see the grove. The caldera and Ember Basin start at sunset. Tap to change the light without interrupting nearby movement.

| Inland grove at Palm Strand | Western Caldera |
| --- | --- |
| ![Folded fronds, scattered stones and grass](grove-100.png) | ![Stone ribs hovering over the caldera](western-caldera-100.png) |
| **Pine Valley** | **Golden Savanna** |
| ![Tiered firs and a moss arch](pine-valley-100.png) | ![A herd feeding by the wind harp](golden-savanna-100.png) |
| **Red Mesa** | **Glacier Lake** |
| ![Red sandstone shards between the towers](red-mesa-100.png) | ![Ice shelves and a column of steam](glacier-lake-100.png) |

![Obsidian petals and cinders at Ember Basin](ember-basin-100.png)

## Model detail

The renderer chooses each mesh using distance, height and the **Plants & rocks** setting. Close trees have branches, leaf folds or layered crowns. Stones use offset, irregular rings with distinct face normals. Smaller models take over farther away. Changing quality keeps the same roots.

| Model | Standard triangles | Detailed triangles |
| --- | ---: | ---: |
| Broadleaf | 109 | 448 |
| Stone | 53 | 204 |
| Grass tuft | 6 | 28 |
| Palm | 96 | 426 |
| Pine | 60 | 464 |
| Acacia | 93 | 448 |
| Cactus | 74 | 322 |

The paired views below keep the camera, loading distance, resolution and sunlight fixed in Pine Valley.

| Simple | Detailed |
| --- | --- |
| ![Simple tree and rock models](pine-wide-simple.png) | ![Detailed tree and rock models](pine-wide-detailed.png) |

[Compare the same detailed models at Near distance](pine-near-detailed.png).

Counts include any contact patch in the mesh. Run `cargo test --locked close_models_add_real_faces -- --nocapture` to check the generated geometry.

## Reproduce the frames

Build the host library with `cargo build --release --locked`. From `target`, run `python3 ../tests/reference.py release/libaster.so` and `python3 ../tests/river.py release/libaster.so`. The first command writes the seven stops, grove and lagoon with their camera data in `reference/`. The second writes water views to `river/`. Both suites check 100% and 55% resolution. For preset and distance changes, run `python3 ../tests/settings.py release/libaster.so`.

[Earlier stages and phone profiling](../README.md) · [Settings and controls](../../../README.md#graphics-settings)
