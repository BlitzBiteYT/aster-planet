#[allow(dead_code)]
#[path = "src/world.rs"]
mod world;
fn main() {
    const SEED: u32 = 734;
    println!("cargo:rustc-env=ASTER_SEED={SEED}");
    println!("cargo:rerun-if-changed=src/world.rs");
    std::fs::write(
        std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap()).join("map"),
        world::bake(2048, 1024, SEED),
    )
    .unwrap();
    let dir = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
    println!("cargo:rerun-if-changed=src/drainage.rs");
    let channel = world::drainage::route(|x, z| world::island(x, z, SEED));
    let bytes: Vec<_> = channel
        .iter()
        .flatten()
        .flat_map(|v| v.to_le_bytes())
        .collect();
    std::fs::write(dir.join("river"), bytes).unwrap();
    std::fs::write(dir.join("isles"), world::with_channel(1024, SEED, &channel)).unwrap();
    std::fs::write(dir.join("relief"), world::relief(2048, 1024, SEED)).unwrap();
    std::fs::write(dir.join("climate"), world::climate(256, SEED)).unwrap();
    std::fs::write(dir.join("clouds"), world::clouds(SEED)).unwrap();
    let mut ridges = Vec::with_capacity(512 * 512 * 4);
    for y in 0..512 {
        for x in 0..512 {
            ridges.extend(world::ridge(
                (x as f32 + 0.5) / 512.,
                (y as f32 + 0.5) / 512.,
            ));
        }
    }
    // Bake central differences before texture filtering, including the wrapped edges.
    let height = |x: usize, y: usize| ridges[2 * ((y % 512) * 512 + x % 512)] as f32;
    let mut normals = Vec::with_capacity(512 * 512 * 4);
    for y in 0..512 {
        for x in 0..512 {
            let dx = height(x + 1, y) - height(x + 511, y);
            let dy = height(x, y + 1) - height(x, y + 511);
            let i = 2 * (y * 512 + x);
            normals.extend([
                ridges[i],
                ridges[i + 1],
                (128. + dx * 1.65) as u8,
                (128. + dy * 1.65) as u8,
            ]);
        }
    }
    std::fs::write(dir.join("ridges"), normals).unwrap();
}
