//! Client-side GUI drawing helpers for all ApiaryWorks machines + custom 104-slot Gene Indexer
//! and in-game Bee Catalog Guide rendered via `host.mod_screen_open`.

use mod_api::{ClientHost, DrawContext, Text};
use productivebees_core::{
    CONFIGURABLE_BEES, GENE_INDEXER_SLOTS, GeneGroup, UPGRADE_ITEMS, find_bee,
    find_breeding_recipe, find_hive_produce,
};

/// Draws the amber accent header + progress bar + optional fluid tank / energy bar on block-entity screens.
pub fn draw_machine_overlay(
    draw: &mut dyn DrawContext,
    origin: [f32; 2],
    title: &str,
    progress_pct: i32,
    honey_pct: Option<i32>,
    energy_pct: Option<i32>,
    badge: Option<&str>,
) {
    let [ox, oy] = origin;

    // Warm golden-amber accent bar across the top
    draw.fill([ox + 6.0, oy + 4.0, 164.0, 2.0], 0xFFF5BE37);

    // Optional right-aligned status badge
    if let Some(b) = badge {
        draw.fill([ox + 126.0, oy + 8.0, 44.0, 10.0], 0xFF2B2114);
        draw.fill([ox + 126.0, oy + 8.0, 44.0, 1.0], 0xFFE5A92D);
        draw.text(b, [ox + 130.0, oy + 9.0], 0xFFFDE68A, false);
    }
    let _ = title;

    // Progress arrow bar (center)
    let p = progress_pct.clamp(0, 100);
    draw.fill([ox + 68.0, oy + 35.0, 28.0, 6.0], 0xFF3A3228);
    if p > 0 {
        let fw = (28.0 * p as f32 / 100.0).round();
        draw.fill([ox + 68.0, oy + 35.0, fw, 6.0], 0xFFF59E0B);
    }
    draw.text(&format!("{p}%"), [ox + 72.0, oy + 44.0], 0xFF404040, false);

    // Honey tank gauge (right vertical bar)
    if let Some(hp) = honey_pct {
        let h = hp.clamp(0, 100);
        draw.fill([ox + 150.0, oy + 18.0, 10.0, 48.0], 0xFF2A241C);
        let fh = (46.0 * h as f32 / 100.0).round();
        if fh > 0.0 {
            draw.fill([ox + 151.0, oy + 65.0 - fh, 8.0, fh], 0xFFFBBF24);
        }
        draw.fill([ox + 151.0, oy + 18.0, 8.0, 1.0], 0xFF57534E);
    }

    // Energy (FE) gauge (left vertical bar)
    if let Some(ep) = energy_pct {
        let e = ep.clamp(0, 100);
        draw.fill([ox + 10.0, oy + 18.0, 8.0, 48.0], 0xFF1F1D26);
        let fh = (46.0 * e as f32 / 100.0).round();
        if fh > 0.0 {
            draw.fill([ox + 11.0, oy + 65.0 - fh, 6.0, fh], 0xFFEF4444);
        }
    }
}

/// Snapshot rendered inside the fullscreen `mod_screen_open("apiaryworks")` overlay.
#[derive(Debug, Clone)]
pub enum CustomScreen {
    GeneIndexer {
        pos: [i32; 3],
        slots: Vec<Option<GeneGroup>>,
        merged_count: u32,
    },
    Guide {
        selected: String,
        scroll: usize,
    },
}

pub fn gene_indexer_layout(gui_size: [f32; 2]) -> (f32, f32, f32, f32) {
    let w = 254.0_f32;
    let h = 186.0_f32;
    let ox = ((gui_size[0] - w) * 0.5).max(8.0);
    let oy = ((gui_size[1] - h) * 0.5).max(8.0);
    (ox, oy, w, h)
}

pub fn draw_custom_screen(
    _host: &dyn ClientHost,
    draw: &mut dyn DrawContext,
    mouse: [f32; 2],
    screen: &CustomScreen,
) {
    let gui_size = draw.size();
    // Dim backdrop
    draw.fill([0.0, 0.0, gui_size[0], gui_size[1]], 0xA812100E);

    match screen {
        CustomScreen::GeneIndexer {
            pos,
            slots,
            merged_count,
        } => {
            let (ox, oy, w, h) = gene_indexer_layout(gui_size);
            draw.fill([ox, oy, w, h], 0xFF28221B);
            draw.fill([ox + 2.0, oy + 2.0, w - 4.0, h - 4.0], 0xFF3A3229);
            draw.fill([ox + 4.0, oy + 4.0, w - 8.0, 2.0], 0xFFF5BE37);

            draw.text(
                &format!(
                    "Gene Indexer (104 Slots)  [{},{},{}]  Merged: {}",
                    pos[0], pos[1], pos[2], merged_count
                ),
                [ox + 8.0, oy + 10.0],
                0xFFFDE68A,
                false,
            );
            draw.text(
                "Click a slot to extract gene | ESC/E to close | Auto-combines to 100%",
                [ox + 8.0, oy + h - 14.0],
                0xFFD6D3D1,
                false,
            );

            // 13 x 8 grid = 104 slots!
            let cols = 13usize;
            let cell = 18.0_f32;
            let gx = ox + 10.0;
            let gy = oy + 24.0;
            let mut hovered_tip: Option<Vec<Text>> = None;

            for i in 0..GENE_INDEXER_SLOTS {
                let col = i % cols;
                let row = i / cols;
                let sx = gx + col as f32 * cell;
                let sy = gy + row as f32 * cell;
                let hovered = mouse[0] >= sx
                    && mouse[0] < sx + 16.0
                    && mouse[1] >= sy
                    && mouse[1] < sy + 16.0;

                draw.fill([sx, sy, 16.0, 16.0], if hovered { 0xFF5C5040 } else { 0xFF231F1A });
                draw.fill([sx, sy, 16.0, 1.0], 0xFF1A1612);
                draw.fill([sx, sy, 1.0, 16.0], 0xFF1A1612);

                if let Some(Some(gg)) = slots.get(i) {
                    let bar_color = if gg.purity >= 100 {
                        0xFF22C55E
                    } else if gg.purity >= 50 {
                        0xFFF59E0B
                    } else {
                        0xFF60A5FA
                    };
                    draw.fill([sx + 2.0, sy + 2.0, 12.0, 12.0], bar_color);
                    let pct_w = (12.0 * gg.purity.min(100) as f32 / 100.0).round();
                    draw.fill([sx + 2.0, sy + 12.0, pct_w, 2.0], 0xFFFFFFFF);
                    if hovered {
                        hovered_tip = Some(vec![
                            Text::literal(format!("{} : {}", gg.attribute.as_str(), gg.value)),
                            Text::literal(format!("Purity: {}%", gg.purity)),
                            Text::literal("Click to take gene"),
                        ]);
                    }
                }
            }

            if let Some(tip) = hovered_tip {
                let _ = draw.gui_tooltip(&tip, mouse);
            }
        }
        CustomScreen::Guide { selected, scroll } => {
            let w = 320.0_f32;
            let h = 210.0_f32;
            let ox = ((gui_size[0] - w) * 0.5).max(8.0);
            let oy = ((gui_size[1] - h) * 0.5).max(8.0);
            draw.fill([ox, oy, w, h], 0xFF261E16);
            draw.fill([ox + 2.0, oy + 2.0, w - 4.0, h - 4.0], 0xFF352B20);
            draw.fill([ox + 4.0, oy + 4.0, w - 8.0, 2.0], 0xFFF5BE37);

            draw.text(
                &format!(
                    "ApiaryWorks Almanac ({} species, {} upgrades) — ESC to close",
                    CONFIGURABLE_BEES.len(),
                    UPGRADE_ITEMS.len()
                ),
                [ox + 10.0, oy + 10.0],
                0xFFFDE68A,
                false,
            );

            // Left list (14 rows)
            let active: Vec<_> = CONFIGURABLE_BEES.iter().filter(|b| b.active_default).collect();
            for (idx, bee) in active.iter().skip(*scroll).take(14).enumerate() {
                let ry = oy + 28.0 + idx as f32 * 12.0;
                let is_sel = bee.id == selected;
                if is_sel {
                    draw.fill([ox + 8.0, ry - 1.0, 118.0, 11.0], 0xFF5A4322);
                }
                draw.fill([ox + 10.0, ry + 1.0, 6.0, 6.0], 0xFF000000 | bee.primary);
                draw.text(
                    bee.display,
                    [ox + 20.0, ry],
                    if is_sel { 0xFFFFFFFF } else { 0xFFE7E5E4 },
                    false,
                );
            }

            // Right detail card
            draw.fill([ox + 132.0, oy + 26.0, 178.0, 170.0], 0xFF2A2218);
            if let Some(bee) = find_bee(selected) {
                let rx = ox + 140.0;
                draw.text(bee.display, [rx, oy + 32.0], 0xFFFCD34D, false);
                draw.fill([rx, oy + 44.0, 24.0, 10.0], 0xFF000000 | bee.primary);
                draw.fill([rx + 28.0, oy + 44.0, 24.0, 10.0], 0xFF000000 | bee.secondary);
                draw.text(&format!("ID: apiaryworks:{}", bee.id), [rx, oy + 60.0], 0xFFD6D3D1, false);
                draw.text(&format!("Category: {}", bee.category), [rx, oy + 72.0], 0xFFD6D3D1, false);
                draw.text(&format!("Flower: {}", bee.flower), [rx, oy + 84.0], 0xFFA7F3D0, false);
                draw.text(&format!("Renderer: {} ({:.1}x)", bee.renderer, bee.size), [rx, oy + 96.0], 0xFFD6D3D1, false);
                draw.text(&format!("Prod: {}", bee.productivity), [rx, oy + 112.0], 0xFFFDE68A, false);
                draw.text(&format!("Behavior: {}", bee.behavior), [rx, oy + 124.0], 0xFFFDE68A, false);
                draw.text(&format!("Weather: {}", bee.weather), [rx, oy + 136.0], 0xFFFDE68A, false);
                if let Some(prod) = find_hive_produce(bee.id) {
                    if let Some(first) = prod.outputs.first() {
                        draw.text(
                            &format!("Output: {} ({})", first.item, first.bee_type),
                            [rx, oy + 154.0],
                            0xFF93C5FD,
                            false,
                        );
                    }
                }
                if find_breeding_recipe(bee.id, "ashy_mining_bee").is_some() {
                    draw.text("Breeding available!", [rx, oy + 170.0], 0xFF86EFAC, false);
                }
            }
        }
    }
}
