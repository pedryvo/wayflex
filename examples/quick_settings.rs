//! Wayflex Example 3: Floating Glass Quick Settings Popover
//!
//! Renders a frosted Frutiger Aero Quick Settings tray popover with 2x3 `flex-wrap`
//! toggle tiles (zero CSS Grid!), brightness/volume progress bars, and `HitTree` verification.

use std::path::PathBuf;

use wayflex::prelude::*;

fn build_quick_settings() -> Node {
    let tiles = [
        ("tile.wifi", "Wi-Fi", "Krystal-5G", true),
        ("tile.bt", "Bluetooth", "WH-1000XM5", true),
        ("tile.aero", "Aero Glass", "Dual-Kawase", true),
        ("tile.night", "Night Light", "Off · 6500K", false),
        ("tile.dnd", "Focus Mode", "Notifications On", false),
        ("tile.vsync", "GPU VSync", "DRM Atomic", true),
    ];

    col()
        .tw("w-full h-full bg-gradient-aero p-5 items-center justify-center")
        .child(
            col()
                .id("popover")
                .tw("w-full h-full glass border border-outline rounded-2xl p-4 gap-3 shadow-lg overflow-hidden")
                .children([
                    // Header
                    row()
                        .tw("items-center justify-between gap-2")
                        .children([
                            text("Quick Settings").tw("text-base font-bold text-primary"),
                            row()
                                .tw("px-2 py-1 rounded-full bg-accent/15 border border-accent")
                                .child(text("Krystal Shell").tw("text-xs font-bold text-accent")),
                        ]),
                    // 2x3 toggle tiles using ONLY flex-row + flex-wrap (NO CSS Grid!)
                    row()
                        .tw("flex-wrap gap-2")
                        .children(tiles.into_iter().map(|(id, title, sub, active)| {
                            let cls = if active {
                                "w-[154px] h-[58px] p-3 gap-0 justify-center rounded-xl bg-accent border border-accent shadow-sm"
                            } else {
                                "w-[154px] h-[58px] p-3 gap-0 justify-center rounded-xl bg-card border border-outline"
                            };
                            let title_cls = if active {
                                "text-sm font-bold text-on-accent truncate"
                            } else {
                                "text-sm font-bold text-primary truncate"
                            };
                            let sub_cls = if active {
                                "text-xs text-on-accent opacity-80 truncate"
                            } else {
                                "text-xs text-muted truncate"
                            };
                            col()
                                .id(id)
                                .selected(active)
                                .tw(cls)
                                .children([text(title).tw(title_cls), text(sub).tw(sub_cls)])
                        })),
                    // Sliders section
                    col()
                        .tw("p-3 gap-3 rounded-xl bg-card border border-outline")
                        .children([
                            slider_row("Brightness", "82%", 0.82),
                            slider_row("PipeWire Volume", "64%", 0.64),
                        ]),
                    spacer(),
                    // Footer bar
                    row()
                        .tw("items-center justify-between pt-2 border-t border-outline")
                        .children([
                            text("Battery 92% · 4h 18m").tw("text-xs font-bold text-muted"),
                            button("btn.settings", "All Settings")
                                .tw("px-3 py-1 rounded-md text-xs text-primary"),
                        ]),
                ]),
        )
}

fn slider_row(label: &str, pct_label: &str, value: f32) -> Node {
    col().tw("gap-1").children([
        row().tw("items-center justify-between").children([
            text(label).tw("text-xs font-bold text-primary"),
            text(pct_label).tw("text-xs font-mono text-accent"),
        ]),
        progress(value).tw("w-full h-2 rounded-full"),
    ])
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let out_dir = std::env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("target/wayflex-examples"));
    std::fs::create_dir_all(&out_dir)?;

    let ui = build_quick_settings();
    let layout = compute_layout(&ui, 390.0, 480.0, 1.5);
    let hits = layout.hit_tree();

    let wifi = hits.rect_of("tile.wifi").expect("Wi-Fi tile");
    assert_eq!(
        hits.hit_test(wifi.x + 20.0, wifi.y + 20.0),
        Some("tile.wifi")
    );

    let mut painter = TinySkiaPainter::new();
    let pixmap = painter.paint(&layout, &ThemeTokens::frutiger_aero())?;
    let out_path = out_dir.join("quick_settings_15x.png");
    pixmap.save_png(&out_path)?;
    println!(
        "Saved {} ({}x{}, scale=1.5x) | hit_test(wifi)={:?}",
        out_path.display(),
        pixmap.width(),
        pixmap.height(),
        hits.hit_test(wifi.x + 20.0, wifi.y + 20.0)
    );
    Ok(())
}
