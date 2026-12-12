use super::*;
extern "C" {
    fn glTexStorage3D(target: u32, levels: i32, fmt: u32, w: i32, h: i32, d: i32);
    fn glCompressedTexSubImage3D(
        target: u32,
        level: i32,
        x: i32,
        y: i32,
        z: i32,
        w: i32,
        h: i32,
        d: i32,
        fmt: u32,
        len: i32,
        data: *const u8,
    );
}
macro_rules! layers {
    ($suffix:literal) => {
        [
            include_bytes!(concat!("../assets/meadow_", $suffix, ".etc2")).as_slice(),
            include_bytes!(concat!("../assets/scree_", $suffix, ".etc2")).as_slice(),
            include_bytes!(concat!("../assets/granite_", $suffix, ".etc2")).as_slice(),
            include_bytes!(concat!("../assets/snow_", $suffix, ".etc2")).as_slice(),
            include_bytes!(concat!("../assets/moss_", $suffix, ".etc2")).as_slice(),
        ]
    };
}
/// Upload prefiltered blocks directly into two ES 3.0 texture arrays.
pub(super) unsafe fn bind(program: u32) {
    const ARRAY: u32 = 0x8c1a;
    const ETC2: u32 = 0x9274;
    for (unit, name, maps) in [
        (3, c"albedo", layers!("color")),
        (4, c"normals", layers!("normal")),
    ] {
        glUniform1i(glGetUniformLocation(program, name.as_ptr().cast()), unit);
        glActiveTexture(0x84c0 + unit as u32);
        let mut id = 0;
        glGenTextures(1, &mut id);
        glBindTexture(ARRAY, id);
        glTexStorage3D(ARRAY, 11, ETC2, 1024, 1024, maps.len() as i32);
        glTexParameteri(ARRAY, 0x2801, 0x2703);
        for (layer, bytes) in maps.into_iter().enumerate() {
            let mut offset = 0;
            for level in 0..=10 {
                let size = 1024_i32 >> level;
                let count = ((size + 3) / 4).pow(2) * 8;
                let end = offset + count as usize;
                glCompressedTexSubImage3D(
                    ARRAY,
                    level,
                    0,
                    0,
                    layer as i32,
                    size,
                    size,
                    1,
                    ETC2,
                    count,
                    bytes[offset..end].as_ptr(),
                );
                offset = end;
            }
        }
    }
}
