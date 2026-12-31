//! Worldgen nest feature registry for ApiaryWorks (`productivebees_core::MOD_ID`).
//!
//! Registers all 27 solitary & dimension nest features mirroring the original
//! `data/<ns>/worldgen/configured_feature/*.json` definitions across Overworld,
//! Nether, and End.
//!
//! ## Platform note (Horizon SDK `32847fd831fbc510add5a2596e3350a8df2d0790`)
//!
//! `Registrar::register_feature_type` exists in `horizon-mod-vocab`, but
//! `FeaturesRegistrar::add_feature_type` is **native-only** and panics when
//! invoked from a `wasm32` mod:
//!
//! > `"feature type {name:?}: a wasm mod cannot register a feature type, only name one a native mod registered in its data pack's features"`
//!
//! Therefore:
//! - On native builds (`#[cfg(not(target_arch = "wasm32"))]`), [`register`]
//!   registers all 27 [`NestFeature`] placers via `registrar.register_feature_type`.
//! - On WASM builds (`#[cfg(target_arch = "wasm32")]`), [`register`] is a safe
//!   no-op so mod startup never panics. The full feature catalog remains
//!   available via [`feature_names`] and [`feature_specs`].
//!
//! ## Integration
//! In `mod/src/lib.rs`:
//! ```ignore
//! mod worldgen;
//! // inside Hooks::register:
//! worldgen::register(registrar);
//! ```

use mod_api::Registrar;

/// Placement strategy matching the original JAR configured features.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NestPlacement {
    /// Replace a matching host block adjacent to air (or at `origin`).
    ReplaceTarget,
    /// Attach on/inside a fungus stem above valid nylium (`decorated_huge_fungus`).
    FungusStem {
        valid_base: &'static str,
        planted: bool,
    },
}

/// Static definition of a single nest worldgen feature.
#[derive(Clone, Copy, Debug)]
pub struct NestFeatureSpec {
    /// Feature id path (without namespace), e.g. `"oak_wood_nest"`.
    pub feature_id: &'static str,
    /// Target nest block path (without namespace), e.g. `"end_stone_nest"`.
    pub nest_block: &'static str,
    /// Host block ids that may be replaced or decorated.
    pub target_blocks: &'static [&'static str],
    /// Whether this feature requires an adjacent air face to place cleanly.
    pub require_air_neighbor: bool,
    /// Placement strategy.
    pub placement: NestPlacement,
}

/// Canonical list of all 27 nest feature ids.
pub const FEATURE_NAMES: &[&str] = &[
    "oak_wood_nest",
    "spruce_wood_nest",
    "birch_wood_nest",
    "dark_oak_wood_nest",
    "jungle_wood_nest",
    "acacia_wood_nest",
    "cherry_wood_nest",
    "mangrove_wood_nest",
    "stone_nest",
    "coarse_dirt_nest",
    "sand_nest",
    "snow_nest",
    "gravel_nest",
    "sugar_cane_nest",
    "slimy_nest",
    "glowstone_nest",
    "soul_sand_nest",
    "nether_quartz_nest",
    "nether_quartz_nest_high",
    "nether_fortress_nest",
    "end_nest",
    "obsidian_pillar_nest",
    "bumble_bee_nest",
    "crimson_fungus_bees",
    "crimson_fungus_bees_grown",
    "warped_fungus_bees",
    "warped_fungus_bees_grown",
];

/// All 27 nest feature specifications derived from the original JAR.
pub const FEATURE_SPECS: &[NestFeatureSpec] = &[
    NestFeatureSpec {
        feature_id: "oak_wood_nest",
        nest_block: "oak_wood_nest",
        target_blocks: &["minecraft:oak_log"],
        require_air_neighbor: true,
        placement: NestPlacement::ReplaceTarget,
    },
    NestFeatureSpec {
        feature_id: "spruce_wood_nest",
        nest_block: "spruce_wood_nest",
        target_blocks: &["minecraft:spruce_log"],
        require_air_neighbor: true,
        placement: NestPlacement::ReplaceTarget,
    },
    NestFeatureSpec {
        feature_id: "birch_wood_nest",
        nest_block: "birch_wood_nest",
        target_blocks: &["minecraft:birch_log"],
        require_air_neighbor: true,
        placement: NestPlacement::ReplaceTarget,
    },
    NestFeatureSpec {
        feature_id: "dark_oak_wood_nest",
        nest_block: "dark_oak_wood_nest",
        target_blocks: &["minecraft:dark_oak_log"],
        require_air_neighbor: true,
        placement: NestPlacement::ReplaceTarget,
    },
    NestFeatureSpec {
        feature_id: "jungle_wood_nest",
        nest_block: "jungle_wood_nest",
        target_blocks: &["minecraft:jungle_log"],
        require_air_neighbor: true,
        placement: NestPlacement::ReplaceTarget,
    },
    NestFeatureSpec {
        feature_id: "acacia_wood_nest",
        nest_block: "acacia_wood_nest",
        target_blocks: &["minecraft:acacia_log"],
        require_air_neighbor: true,
        placement: NestPlacement::ReplaceTarget,
    },
    NestFeatureSpec {
        feature_id: "cherry_wood_nest",
        nest_block: "cherry_wood_nest",
        target_blocks: &["minecraft:cherry_log"],
        require_air_neighbor: true,
        placement: NestPlacement::ReplaceTarget,
    },
    NestFeatureSpec {
        feature_id: "mangrove_wood_nest",
        nest_block: "mangrove_wood_nest",
        target_blocks: &["minecraft:mangrove_log"],
        require_air_neighbor: true,
        placement: NestPlacement::ReplaceTarget,
    },
    NestFeatureSpec {
        feature_id: "stone_nest",
        nest_block: "stone_nest",
        target_blocks: &["minecraft:stone"],
        require_air_neighbor: true,
        placement: NestPlacement::ReplaceTarget,
    },
    NestFeatureSpec {
        feature_id: "coarse_dirt_nest",
        nest_block: "coarse_dirt_nest",
        target_blocks: &["minecraft:coarse_dirt"],
        require_air_neighbor: true,
        placement: NestPlacement::ReplaceTarget,
    },
    NestFeatureSpec {
        feature_id: "sand_nest",
        nest_block: "sand_nest",
        target_blocks: &["minecraft:sand"],
        require_air_neighbor: true,
        placement: NestPlacement::ReplaceTarget,
    },
    NestFeatureSpec {
        feature_id: "snow_nest",
        nest_block: "snow_nest",
        target_blocks: &["minecraft:snow", "minecraft:snow_block"],
        require_air_neighbor: true,
        placement: NestPlacement::ReplaceTarget,
    },
    NestFeatureSpec {
        feature_id: "gravel_nest",
        nest_block: "gravel_nest",
        target_blocks: &["minecraft:gravel"],
        require_air_neighbor: true,
        placement: NestPlacement::ReplaceTarget,
    },
    NestFeatureSpec {
        feature_id: "sugar_cane_nest",
        nest_block: "sugar_cane_nest",
        target_blocks: &["minecraft:sugar_cane"],
        require_air_neighbor: false,
        placement: NestPlacement::ReplaceTarget,
    },
    NestFeatureSpec {
        feature_id: "slimy_nest",
        nest_block: "slimy_nest",
        target_blocks: &["minecraft:grass_block"],
        require_air_neighbor: true,
        placement: NestPlacement::ReplaceTarget,
    },
    NestFeatureSpec {
        feature_id: "glowstone_nest",
        nest_block: "glowstone_nest",
        target_blocks: &["minecraft:glowstone"],
        require_air_neighbor: true,
        placement: NestPlacement::ReplaceTarget,
    },
    NestFeatureSpec {
        feature_id: "soul_sand_nest",
        nest_block: "soul_sand_nest",
        target_blocks: &["minecraft:soul_sand"],
        require_air_neighbor: true,
        placement: NestPlacement::ReplaceTarget,
    },
    NestFeatureSpec {
        feature_id: "nether_quartz_nest",
        nest_block: "nether_quartz_nest",
        target_blocks: &["minecraft:nether_quartz_ore"],
        require_air_neighbor: true,
        placement: NestPlacement::ReplaceTarget,
    },
    NestFeatureSpec {
        feature_id: "nether_quartz_nest_high",
        nest_block: "nether_quartz_nest",
        target_blocks: &["minecraft:nether_quartz_ore"],
        require_air_neighbor: true,
        placement: NestPlacement::ReplaceTarget,
    },
    NestFeatureSpec {
        feature_id: "nether_fortress_nest",
        nest_block: "nether_brick_nest",
        target_blocks: &["minecraft:nether_bricks"],
        require_air_neighbor: true,
        placement: NestPlacement::ReplaceTarget,
    },
    NestFeatureSpec {
        feature_id: "end_nest",
        nest_block: "end_stone_nest",
        target_blocks: &["minecraft:end_stone"],
        require_air_neighbor: true,
        placement: NestPlacement::ReplaceTarget,
    },
    NestFeatureSpec {
        feature_id: "obsidian_pillar_nest",
        nest_block: "obsidian_nest",
        target_blocks: &["minecraft:obsidian"],
        require_air_neighbor: true,
        placement: NestPlacement::ReplaceTarget,
    },
    NestFeatureSpec {
        feature_id: "bumble_bee_nest",
        nest_block: "bumble_bee_nest",
        target_blocks: &["minecraft:grass_block"],
        require_air_neighbor: true,
        placement: NestPlacement::ReplaceTarget,
    },
    NestFeatureSpec {
        feature_id: "crimson_fungus_bees",
        nest_block: "crimson_bee_nest",
        target_blocks: &["minecraft:crimson_stem"],
        require_air_neighbor: false,
        placement: NestPlacement::FungusStem {
            valid_base: "minecraft:crimson_nylium",
            planted: false,
        },
    },
    NestFeatureSpec {
        feature_id: "crimson_fungus_bees_grown",
        nest_block: "crimson_bee_nest",
        target_blocks: &["minecraft:crimson_stem"],
        require_air_neighbor: false,
        placement: NestPlacement::FungusStem {
            valid_base: "minecraft:crimson_nylium",
            planted: true,
        },
    },
    NestFeatureSpec {
        feature_id: "warped_fungus_bees",
        nest_block: "warped_bee_nest",
        target_blocks: &["minecraft:warped_stem"],
        require_air_neighbor: false,
        placement: NestPlacement::FungusStem {
            valid_base: "minecraft:warped_nylium",
            planted: false,
        },
    },
    NestFeatureSpec {
        feature_id: "warped_fungus_bees_grown",
        nest_block: "warped_bee_nest",
        target_blocks: &["minecraft:warped_stem"],
        require_air_neighbor: false,
        placement: NestPlacement::FungusStem {
            valid_base: "minecraft:warped_nylium",
            planted: true,
        },
    },
];

/// Returns all 27 registered nest feature names (without namespace).
pub fn feature_names() -> &'static [&'static str] {
    FEATURE_NAMES
}

/// Returns the full static specification slice for all 27 nest features.
#[allow(dead_code)]
pub fn feature_specs() -> &'static [NestFeatureSpec] {
    FEATURE_SPECS
}

/// Register all 27 nest worldgen features on `registrar`.
///
/// On native targets this calls `registrar.register_feature_type` for each
/// feature under `productivebees_core::MOD_ID`. On `wasm32` this is a no-op
/// because Horizon SDK `32847fd` rejects `add_feature_type` in WASM mods.
pub fn register(registrar: &mut dyn Registrar) {
    #[cfg(not(target_arch = "wasm32"))]
    {
        native::register_all(registrar);
    }
    #[cfg(target_arch = "wasm32")]
    {
        let _ = registrar;
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod native {
    use super::{FEATURE_SPECS, NestFeatureSpec, NestPlacement};
    use mod_api::{BlockKey, BlockUpdateFlags, FeatureContext, FeatureError, FeatureType, Registrar};
    use productivebees_core::MOD_ID;
    use std::sync::OnceLock;

    const CARDINAL_OFFSETS: &[[i32; 3]] = &[
        [1, 0, 0],
        [-1, 0, 0],
        [0, 1, 0],
        [0, -1, 0],
        [0, 0, 1],
        [0, 0, -1],
    ];

    /// Parameterized worldgen placer for a single nest feature.
    ///
    /// `nest_key` is resolved lazily once the completed block registry is
    /// published via `mod_api::block_key`. `OnceLock` is write-once and
    /// thread-safe, so placement remains deterministic across worker threads.
    pub struct NestFeature {
        spec: &'static NestFeatureSpec,
        nest_full_id: String,
        nest_key: OnceLock<Option<BlockKey>>,
    }

    impl NestFeature {
        pub fn new(spec: &'static NestFeatureSpec) -> Self {
            Self {
                spec,
                nest_full_id: format!("{MOD_ID}:{}", spec.nest_block),
                nest_key: OnceLock::new(),
            }
        }

        fn resolve_nest_key(&self) -> Option<BlockKey> {
            *self
                .nest_key
                .get_or_init(|| mod_api::block_key(&self.nest_full_id))
        }

        fn has_air_neighbor(&self, context: &mut dyn FeatureContext, pos: [i32; 3]) -> bool {
            for [dx, dy, dz] in CARDINAL_OFFSETS {
                let npos = [pos[0] + dx, pos[1] + dy, pos[2] + dz];
                if let Some(state) = context.block(npos) {
                    if context.is_air(state) {
                        return true;
                    }
                }
            }
            false
        }

        fn matches_target(&self, context: &dyn FeatureContext, block: BlockKey) -> bool {
            let Ok(name) = context.metadata().name(block) else {
                return false;
            };
            self.spec.target_blocks.iter().any(|&t| t == name)
        }
    }

    impl FeatureType for NestFeature {
        fn place(
            &self,
            context: &mut dyn FeatureContext,
            origin: [i32; 3],
        ) -> Result<bool, FeatureError> {
            if !context.ensure_can_write(origin) {
                return Ok(false);
            }
            let Some(nest_key) = self.resolve_nest_key() else {
                return Ok(false);
            };
            let Some(current) = context.block(origin) else {
                return Ok(false);
            };
            if !self.matches_target(context, current.block()) {
                return Ok(false);
            }

            match self.spec.placement {
                NestPlacement::ReplaceTarget => {
                    if self.spec.require_air_neighbor && !self.has_air_neighbor(context, origin) {
                        return Ok(false);
                    }
                }
                NestPlacement::FungusStem { valid_base, .. } => {
                    let below = [origin[0], origin[1] - 1, origin[2]];
                    let Some(below_state) = context.block(below) else {
                        return Ok(false);
                    };
                    let Ok(below_name) = context.metadata().name(below_state.block()) else {
                        return Ok(false);
                    };
                    if below_name != valid_base && !self.matches_target(context, below_state.block())
                    {
                        return Ok(false);
                    }
                }
            }

            let state = context.state(nest_key);
            let placed = context.set_block(
                origin,
                state,
                BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS,
            );
            Ok(placed)
        }
    }

    pub fn register_all(registrar: &mut dyn Registrar) {
        for spec in FEATURE_SPECS {
            let id = format!("{MOD_ID}:{}", spec.feature_id);
            registrar.register_feature_type(&id, Vec::new(), NestFeature::new(spec));
        }
    }
}
