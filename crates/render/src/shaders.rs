//! Which files make up each shader module.

const COMMON_WGSL: &str = include_str!("../shaders/common.wgsl");
const MATERIALS_WGSL: &str = include_str!("../shaders/materials.wgsl");
const BRDF_WGSL: &str = include_str!("../shaders/brdf.wgsl");

pub const ATMO: &[&str] = &[include_str!("../shaders/atmo.wgsl")];
pub const NOISE: &[&str] = &[include_str!("../shaders/noise.wgsl")];
pub const MIPS: &[&str] = &[include_str!("../shaders/mips.wgsl")];
pub const TEXSYNTH: &[&str] = &[include_str!("../shaders/texsynth.wgsl")];
pub const RELIEF: &[&str] = &[include_str!("../shaders/relief.wgsl")];
pub const TERRAIN: &[&str] = &[COMMON_WGSL, MATERIALS_WGSL, include_str!("../shaders/terrain.wgsl")];
pub const SCENE: &[&str] = &[COMMON_WGSL, MATERIALS_WGSL, include_str!("../shaders/scene.wgsl"), include_str!("../shaders/face.wgsl"), include_str!("../shaders/impostor.wgsl")];
pub const GRASS_FILL: &[&str] = &[COMMON_WGSL, MATERIALS_WGSL, include_str!("../shaders/grass.wgsl")];
pub const GRASS_DRAW: &[&str] = &[COMMON_WGSL, MATERIALS_WGSL, include_str!("../shaders/grass_draw.wgsl")];
pub const SSAO: &[&str] = &[COMMON_WGSL, include_str!("../shaders/ssao.wgsl")];
pub const CUMULUS: &[&str] = &[include_str!("../shaders/cumulus.wgsl")];
pub const LIGHTING: &[&str] = &[COMMON_WGSL, BRDF_WGSL, include_str!("../shaders/skybox.wgsl"), include_str!("../shaders/cel.wgsl"), include_str!("../shaders/lighting.wgsl")];
pub const WATER: &[&str] = &[COMMON_WGSL, BRDF_WGSL, include_str!("../shaders/water.wgsl")];
pub const VOLUME: &[&str] = &[COMMON_WGSL, include_str!("../shaders/volume.wgsl")];
pub const FX: &[&str] = &[COMMON_WGSL, include_str!("../shaders/fx.wgsl")];
pub const POST: &[&str] = &[COMMON_WGSL, include_str!("../shaders/post.wgsl")];
pub const EXPOSURE: &[&str] = &[include_str!("../shaders/exposure.wgsl")];

/// Joins the files of a module.
pub fn join(parts: &[&str]) -> String {
    let mut src = String::from("diagnostic(off, derivative_uniformity);\n");
    for p in parts {
        src.push_str(p);
        src.push('\n');
    }
    src
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use wgpu::naga;

    #[test]
    fn every_shader_is_valid() {
        let all: &[(&str, &[&str])] = &[
            ("atmo", ATMO),
            ("noise", NOISE),
            ("mips", MIPS),
            ("texsynth", TEXSYNTH),
            ("relief", RELIEF),
            ("terrain", TERRAIN),
            ("scene", SCENE),
            ("grass fill", GRASS_FILL),
            ("grass draw", GRASS_DRAW),
            ("ssao", SSAO),
            ("cumulus", CUMULUS),
            ("lighting", LIGHTING),
            ("water", WATER),
            ("volume", VOLUME),
            ("fx", FX),
            ("post", POST),
            ("exposure", EXPOSURE),
        ];
        let mut bad = String::new();
        for (name, parts) in all {
            let src = join(parts);
            match naga::front::wgsl::parse_str(&src) {
                Err(e) => bad += &format!("--- {name}\n{}\n", e.emit_to_string(&src)),
                Ok(m) => {
                    let mut v = naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::default());
                    if let Err(e) = v.validate(&m) {
                        bad += &format!("--- {name}\n{}\n", e.emit_to_string(&src));
                    }
                }
            }
        }
        assert!(bad.is_empty(), "\n{bad}");
    }
}
