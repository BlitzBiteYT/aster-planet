#[path = "src/world.rs"]
mod world;
fn main() {
    println!("cargo:rerun-if-changed=src/world.rs");
    std::fs::write(
        std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap()).join("map"),
        world::bake(2048, 1024, 734),
    )
    .unwrap();
}
