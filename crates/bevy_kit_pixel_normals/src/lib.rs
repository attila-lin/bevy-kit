//! Normal map and light mask generation for pixel art. No Bevy dependency.
//!
//! Rust port of the texture generator in Pixel Art Lighter v3.6.0
//! (<https://www.moonfell-rpg.com/pixel-lighter>, page.html sha256
//! `060561405f0a3e0604956a1e1b8dc82f5ae4e04378f67a71c459c2183bd89c11`).
//! Ported code: Copyright (c) 2026 Red Hat Sprite, MIT License; see the
//! crate `NOTICE` file for the full upstream notice.
//!
//! The algorithm groups same-colour 4-connected pixels into regions, builds a
//! height field from `sqrt(distance to silhouette)` plus luminance, blurs it,
//! takes per-pixel gradients, then gives every region one quantised normal
//! (8 directions x 4 tilts + flat = 33 normals). Large regions may split into
//! facets; dark thin outlines borrow the normal of their neighbours; 1-2 px
//! fragments merge into a neighbour.
//!
//! Output is byte-identical to the upstream JavaScript for the golden
//! fixtures in `tests/`. Normal maps use the OpenGL / Y+ convention (+G faces
//! image up), which is Bevy's convention: do not set `flip_normal_map_y`.

mod generate;
mod js;

pub use generate::{generate_light_mask, generate_normal_map};

/// Upstream presets (Pixel Art Lighter `presetDefaults`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Preset {
    #[default]
    Object,
    Character,
    Terrain,
    Architecture,
}

impl Preset {
    pub const ALL: [Preset; 4] = [
        Preset::Object,
        Preset::Character,
        Preset::Terrain,
        Preset::Architecture,
    ];

    /// Upstream preset key.
    pub fn name(self) -> &'static str {
        match self {
            Preset::Object => "object",
            Preset::Character => "character",
            Preset::Terrain => "terrain",
            Preset::Architecture => "architecture",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|p| p.name() == name)
    }
}

/// Normal map options. Field names follow the upstream UI.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NormalParams {
    pub preset: Preset,
    /// "Shape Strength" percent (0..200). Scales gradients before
    /// quantisation; also sets the architecture tilt.
    pub strength: f64,
    /// "Normal Strength" percent (0..300). Scales the final xy.
    pub normal_strength: f64,
    /// "Edge Width": height-field blur passes (0..6).
    pub edge_width: u32,
    /// "Facet Splitting" (0..100). 0 disables splitting.
    pub facets: f64,
    /// "Merge Outlines": dark thin regions borrow neighbour normals.
    pub merge: bool,
    /// Treat this exact RGB as background (upstream "hide background").
    pub background: Option<[u8; 3]>,
}

impl NormalParams {
    /// Upstream UI defaults for a preset.
    pub fn preset(preset: Preset) -> Self {
        let (strength, facets, edge_width) = match preset {
            Preset::Object => (100.0, 35.0, 3),
            Preset::Character => (65.0, 15.0, 2),
            Preset::Terrain => (110.0, 50.0, 3),
            Preset::Architecture => (100.0, 20.0, 1),
        };
        Self {
            preset,
            strength,
            normal_strength: 100.0,
            edge_width,
            facets,
            merge: true,
            background: None,
        }
    }
}

impl Default for NormalParams {
    fn default() -> Self {
        Self::preset(Preset::Object)
    }
}

/// Light mask options (upstream mask generator defaults). The mask scales
/// direct light only; ambient is untouched.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MaskParams {
    /// "Shading Strength" percent.
    pub strength: f64,
    /// Minimum received light, 0..255.
    pub floor: f64,
    /// Maximum received light, 0..255.
    pub ceiling: f64,
    /// Cavity darkening percent for dark regions surrounded by bright ones.
    pub cavity: f64,
    /// Treat this exact RGB as background.
    pub background: Option<[u8; 3]>,
}

impl Default for MaskParams {
    fn default() -> Self {
        Self {
            strength: 100.0,
            floor: 20.0,
            ceiling: 255.0,
            cavity: 35.0,
            background: None,
        }
    }
}
