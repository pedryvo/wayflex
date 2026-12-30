//! Wayflex Example 1: Frutiger Aero & Metro Control Dashboard
//!
//! Renders `aero_dashboard_1x.png`, `aero_dashboard_15x.png`, and `metro_dashboard_1x.png`
//! using 100% pure Flexbox (`wayflex`) + `TinySkiaPainter`.

use std::path::PathBuf;

use wayflex::prelude::*;

const LOGO_SVG: &str = include_str!("../assets/wayflex-logo.svg");

fn build_dashboard(theme_name: &str) -> Node {
    let nav_items = [
        ("nav.appearance", "Appearance & Glass", true),
        ("nav.displays", "Displays & HiDPI", false),
        ("nav.menus", "Start Menu & Dock", false),
        ("nav.cursors", "Aero Cursors", false),
        ("nav.audio", "PipeWire 10-Band EQ", false),
        ("nav.gpu", "DRM/KMS GPU Pipeline", false),
    ];

    let themes = [
        ("theme.aero", "Frutiger Aero", theme_name == "Frutiger Aero"),
        ("theme.dark", "Dark Aero", theme_name == "Dark Aero"),
        ("theme.metro", "Metro", theme_name == "Metro"),
        (
            "theme.plastik",
            "Plastik 2026",
            theme_name == "Plastik 2026",
        ),
    ];

    let metric_cards = [
        (
            "card.gpu",
            "GPU Compositor",
            "DRM/KMS · GBM + EGL",
            "60.0 FPS · VBlank",
            0.22_f32,
        ),
        (
            "card.layout",
            "Flexbox Layout Engine",
            "Taffy 0.17 (Pure Flexbox)",
            "0.18 ms / frame",
            0.14_f32,
        ),
        (
            "card.memory",
            "Surface Atlas VRAM",
            "HiDPI 1.5x Physical Backing",
            "48 MiB / 256 MiB",
            0.38_f32,
        ),
        (
            "card.glass",
            "Dual-Kawase Blur",
            "Specular Rim + Glass Sheen",
            "Active · 4 Passes",
            0.86_f32,
        ),
    ];

    col()
        .tw("w-full h-full bg-surface overflow-hidden")
        .children([
            // Luminous Aero / Metro Header
            row()
                .id("header")
                .tw("h-[54px] px-4 gap-3 items-center justify-between glass-dark border-b border-outline")
                .children([
                    row().tw("gap-3 items-center min-w-0 flex-1").children([
                        icon_svg(LOGO_SVG, 30.0),
                        col().tw("gap-0 min-w-0").children([
                            text("Wayflex Control Center")
                                .tw("text-base font-bold text-on-accent truncate"),
                            text("100% Pure Flexbox · Zero CSS Grid · Wayland & Smithay")
                                .tw("text-xs text-on-accent opacity-80 truncate"),
                        ]),
                    ]),
                    row().tw("gap-2 items-center shrink-0").children([
                        button("btn.reset", "Reset Defaults")
                            .tw("px-3 py-1 rounded-md text-xs text-primary"),
                        button("btn.apply", "Apply Theme")
                            .tw("px-4 py-1 rounded-md bg-accent border-accent text-xs font-bold text-on-accent"),
                    ]),
                ]),
            // Main 2-column Flexbox body
            row()
                .tw("flex-1 min-h-0 p-4 gap-4 overflow-hidden")
                .children([
                    // Sidebar
                    col()
                        .id("sidebar")
                        .tw("w-[215px] shrink-0 glass border border-outline rounded-xl p-3 gap-1 shadow-sm")
                        .child(
                            text("SYSTEM MODULES")
                                .tw("text-xs font-bold text-muted px-2 py-1"),
                        )
                        .children(nav_items.into_iter().map(|(id, label, active)| {
                            let cls = if active {
                                "h-[34px] px-3 items-center rounded-lg bg-accent text-sm font-bold text-on-accent shadow-sm"
                            } else {
                                "h-[34px] px-3 items-center rounded-lg text-sm text-primary hover:bg-accent/15"
                            };
                            row()
                                .id(id)
                                .selected(active)
                                .tw(cls)
                                .child(text(label).tw("truncate"))
                        }))
                        .child(spacer())
                        .child(
                            col()
                                .tw("p-3 rounded-lg bg-panel border border-outline gap-1")
                                .children([
                                    text("Active Preset").tw("text-xs font-bold text-muted"),
                                    text(theme_name).tw("text-sm font-bold text-accent truncate"),
                                ]),
                        ),
                    // Right Fluid Workspace
                    col()
                        .tw("flex-1 min-w-0 gap-4 overflow-hidden")
                        .children([
                            // Theme selector strip (pure flex-row + flex-wrap)
                            col()
                                .tw("glass border border-outline rounded-xl p-4 gap-3 shadow-sm")
                                .children([
                                    row()
                                        .tw("items-center justify-between gap-2")
                                        .children([
                                            text("Design System Theme")
                                                .tw("text-base font-bold text-primary"),
                                            text("Hot-reloadable TOML tokens")
                                                .tw("text-xs text-muted"),
                                        ]),
                                    row()
                                        .tw("flex-wrap gap-2")
                                        .children(themes.into_iter().map(|(id, label, sel)| {
                                            let cls = if sel {
                                                "px-4 py-2 rounded-lg bg-accent border border-accent text-sm font-bold text-on-accent shadow-sm"
                                            } else {
                                                "px-4 py-2 rounded-lg bevel border border-outline text-sm text-primary"
                                            };
                                            row()
                                                .id(id)
                                                .selected(sel)
                                                .tw(cls)
                                                .child(text(label))
                                        })),
                                ]),
                            // Multi-card flex-wrap showcase (2x2 via flex-wrap + basis, NO CSS Grid!)
                            row()
                                .tw("flex-1 flex-wrap gap-3 content-start")
                                .children(metric_cards.into_iter().map(
                                    |(id, title, subtitle, reading, pct)| {
                                        col()
                                            .id(id)
                                            .tw("w-[300px] grow bg-card border border-outline rounded-xl p-4 gap-2 shadow-sm")
                                            .children([
                                                row()
                                                    .tw("items-center justify-between gap-2")
                                                    .children([
                                                        text(title)
                                                            .tw("text-sm font-bold text-primary truncate"),
                                                        text(reading)
                                                            .tw("text-xs font-mono text-accent shrink-0"),
                                                    ]),
                                                text(subtitle)
                                                    .tw("text-xs text-muted truncate"),
                                                spacer(),
                                                progress(pct).tw("w-full h-2 rounded-full"),
                                            ])
                                    },
                                )),
                        ]),
                ]),
            // Status Footer
            row()
                .tw("h-[30px] px-4 items-center justify-between bg-panel border-t border-outline text-xs text-muted")
                .children([
                    text("wayflex v0.1.0 · Pure Flexbox Layout + Automatic HitTree + TinySkiaPainter")
                        .tw("truncate"),
                    text("GPL-3.0-only · Rust 2024").tw("font-mono shrink-0"),
                ]),
        ])
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let out_dir = std::env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("target/wayflex-examples"));
    std::fs::create_dir_all(&out_dir)?;

    let mut painter = TinySkiaPainter::new();

    let jobs = [
        (
            "aero_dashboard_1x.png",
            ThemeTokens::frutiger_aero(),
            1.0_f32,
        ),
        (
            "aero_dashboard_15x.png",
            ThemeTokens::frutiger_aero(),
            1.5_f32,
        ),
        (
            "dark_aero_dashboard_1x.png",
            ThemeTokens::dark_aero(),
            1.0_f32,
        ),
        ("metro_dashboard_1x.png", ThemeTokens::metro(), 1.0_f32),
    ];

    for (filename, tokens, scale) in jobs {
        let ui = build_dashboard(&tokens.name);
        let layout = compute_layout(&ui, 920.0, 560.0, scale);
        let hits = layout.hit_tree();
        let apply_rect = hits.rect_of("btn.apply").expect("Apply button hitbox");
        let pixmap = painter.paint(&layout, &tokens)?;
        let out_path = out_dir.join(filename);
        pixmap.save_png(&out_path)?;
        println!(
            "Saved {} ({}x{}, scale={:.1}x) | btn.apply=({:.0},{:.0} {:.0}x{:.0})",
            out_path.display(),
            pixmap.width(),
            pixmap.height(),
            scale,
            apply_rect.x,
            apply_rect.y,
            apply_rect.width,
            apply_rect.height
        );
    }

    Ok(())
}
