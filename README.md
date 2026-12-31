# ApiaryWorks

> **Status: Beta (`v0.1.0`)** — Clean-room automated beekeeping & resource-production mod for the **Horizon** engine (`api = "0.2"`, WASM-compatible), inspired by Productive Bees.

---

## Overview

**ApiaryWorks** brings deep apiculture and automated resource production to Horizon, written from scratch in Rust (`apiaryworks-core` + `apiaryworks` Horizon mod) with **100% original procedurally generated visuals** in a **Royal Teal & Copper-Amber** botanical apiary palette.

- **88 blocks**: 11 wood-variant advanced beehives, 2 special hives (`bamboo_hive`, `dragon_egg_hive`), 26 biome nest blocks, 12 processing machines (`centrifuge`, `powered_centrifuge`, `heated_centrifuge`, `bottler`, `breeding_chamber`, `incubator`, `gene_indexer`, `catcher`, `honey_generator`, `feeder`, `cryo_stasis`, `jar_oak`), and utility/comb/petrified honey blocks.
- **66 items (including 17 upgrades)**: Bee cages, honey treats, gene samples, tools, spawn eggs, and speed/productivity/block/range/simulation/filter upgrades.
- **48 original/curated configurable bee species** (all active by default: 20 vanilla resource bees + 28 original ApiaryWorks species) + **23 fixed bees** (9 hive bees + 13 solitary bees + bumble bee / variants).
- **104-slot Gene Indexer** and **12 custom machine/hive menus** with **160 recipes** (`71` hive produce, `49` centrifuge, `32` breeding, `24` conversion, `10` block conversion, `6` item conversion, `5` bottler, `26` spawning).
- **ApiaryWorks Almanac** in-game guide (`/aw guide`).
- **27 worldgen nest feature definitions** (`27` configured features, `25` placed features).
- **Autonomous bee & `bee_bomb` AI** with entity tick behavior.
- **100% original procedural artwork**: custom 256×256 RGBA icon (`mod/icon.png` via `scripts/generate_icon.py`) and **182 original `aw_*.png` textures** (`70,586 bytes` total, generated from scratch via `scripts/generate_original_assets.py` using Pillow only).
- **Package & Tests**: `apiaryworks.hmod` (`4,757,494 bytes`, Horizon `api = "0.2"` WASM); `apiaryworks-core` workspace tests passing (`6/6`).

### Inspiration & Credits

ApiaryWorks is inspired by the gameplay design of:
- **[Productive Bees](https://modrinth.com/mod/productivebees)** by LobsterJonn / JDKDigital
- **[ProductiveLib](https://github.com/JDKDigital/productivelib)** by JDKDigital

**Clean-room notice**: ApiaryWorks is an independent clean-room Rust/WASM implementation written for Horizon. All **182 `aw_*.png` textures**, models, and icon (`mod/icon.png`) are **100% scratch-drawn procedurally** — no copied or recolored assets and no translated code from Productive Bees or ProductiveLib are included.

### Status: Beta / Known WASM Limitations

This release targets Horizon **`api = "0.2"`** and ships as a **WASM** `.hmod` (`side = "both"`).

- **Native-only worldgen feature registration**: Horizon's `Registrar::register_feature_type` is only available on native targets. On WASM builds (`#[cfg(target_arch = "wasm32")]`), `worldgen::register` is safely guarded as a no-op while all 27 `worldgen/configured_feature` and 25 `worldgen/placed_feature` JSON definitions remain bundled inside the `.hmod`.
- Because this build is in **Beta**, please report any gameplay, UI, or compatibility issues via GitHub Issues.

---

## Commands (`/aw`)

| Command | Description |
| --- | --- |
| `/aw info` | Show mod summary and version info |
| `/aw list` | List configurable bees, active count, fixed bees, upgrades, and hives |
| `/aw upgrades` | List all 17 upgrade items |
| `/aw nests` | List all nest blocks |
| `/aw bee <species>` | Inspect a bee species (category, flower, renderer, output) |
| `/aw give_cage <species>` | Give a bee cage for the specified species |
| `/aw give_gene <attr> <value> <purity>` | Give a gene sample with the specified attribute, value, and purity |
| `/aw guide` | Open/give the **ApiaryWorks Almanac** guide |

---

## Installation

1. Download `apiaryworks.hmod` from the [GitHub Releases](https://github.com/markinhozz1/apiaryworks-horizon/releases) page.
2. Place `apiaryworks.hmod` into your Horizon mods folder:
   - **Windows**: `%APPDATA%\horizon\horizon-mods\apiaryworks.hmod`
   - **Linux / macOS**: your Horizon data directory's `horizon-mods/` folder.
3. Enable it in `horizon-mods.txt` by adding:
   ```text
   mod.apiaryworks:true
   ```
4. Launch Horizon.

---

## Building from Source

Prerequisites: Rust toolchain, `cargo-horizon-mod`, and Python 3 with Pillow (only if regenerating assets).

```sh
# Run unit tests for the core crate
cargo test --workspace

# (Optional) Regenerate original textures, models, blockstates, and lang files
python scripts/generate_original_assets.py

# Build the WASM .hmod package
cargo-horizon-mod build --wasm

# Validate the built artifact
cargo-horizon-mod check target/horizon-mod/apiaryworks.hmod --json
```

---

## Resumo em Português (Beta)

**ApiaryWorks** (`v0.1.0`) é um mod clean-room de apicultura automatizada e produção de recursos para a engine **Horizon** (`api = "0.2"`, compatível com WASM), inspirado em Productive Bees e com **arte procedural 100% original** em **Royal Teal & Copper-Amber**.

- **88 blocos**, **66 itens** (incluindo **17 upgrades**), **48 abelhas configuráveis originais** (todas ativas por padrão: 20 de recursos vanilla + 28 espécies originais ApiaryWorks) + **23 fixas**.
- **Gene Indexer** de 104 slots, **12 menus**, **160 receitas** (`71` produção em colmeia, `49` centrífuga, `32` cruzamento, `24` conversão), guia **ApiaryWorks Almanac** (`/aw guide`) e **27 definições de ninhos de worldgen**.
- **182 texturas originais `aw_*.png`** geradas por código (`scripts/generate_original_assets.py`).
- **IA autônoma de abelhas e `bee_bomb`**.
- **Nota de compatibilidade WASM**: em builds WASM (`api = "0.2"`), `register_feature_type` (exclusivo de builds nativas) é protegido com um no-op seguro; os JSONs de worldgen continuam empacotados no `.hmod`.
- **Tradução incluída**: `en_us` e `pt_br`.

---

## License

Licensed under the [MIT License](LICENSE).  
Copyright (c) 2026 ApiaryWorks.
