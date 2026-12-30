//! Wayflex Example 2: Folio-inspired 3-Column File Manager (Krate Aero Edition)
//!
//! Demonstrates 100% pure-Flexbox multi-column layout + `flex-wrap` icon cards +
//! automatic `cosmic-text` ellipsis truncation (`truncate`) without a single line of CSS Grid.

use std::path::PathBuf;

use wayflex::prelude::*;

const FOLDER_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64">
  <defs>
    <linearGradient id="fg" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#7DD3FC"/>
      <stop offset="100%" stop-color="#0284C7"/>
    </linearGradient>
    <linearGradient id="fg2" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#E0F7FA" stop-opacity="0.75"/>
      <stop offset="100%" stop-color="#38BDF8" stop-opacity="0.1"/>
    </linearGradient>
  </defs>
  <path d="M6 16a6 6 0 0 1 6-6h14l6 6h20a6 6 0 0 1 6 6v28a6 6 0 0 1-6 6H12a6 6 0 0 1-6-6V16z" fill="url(#fg)" stroke="#FFFFFF" stroke-opacity="0.8" stroke-width="1.8"/>
  <rect x="9" y="21" width="46" height="14" rx="4" fill="url(#fg2)"/>
</svg>"##;

const CODE_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64">
  <defs>
    <linearGradient id="cg" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#A7F3D0"/>
      <stop offset="100%" stop-color="#059669"/>
    </linearGradient>
  </defs>
  <rect x="12" y="6" width="40" height="52" rx="7" fill="url(#cg)" stroke="#FFFFFF" stroke-opacity="0.85" stroke-width="1.8"/>
  <path d="M26 26l-6 6 6 6M38 26l6 6-6 6M34 22l-4 20" fill="none" stroke="#FFFFFF" stroke-width="3" stroke-linecap="round" stroke-linejoin="round"/>
</svg>"##;

const IMAGE_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64">
  <defs>
    <linearGradient id="ig" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#38BDF8"/>
      <stop offset="65%" stop-color="#0EA5E9"/>
      <stop offset="100%" stop-color="#22C55E"/>
    </linearGradient>
  </defs>
  <rect x="8" y="10" width="48" height="44" rx="8" fill="url(#ig)" stroke="#FFFFFF" stroke-opacity="0.85" stroke-width="2"/>
  <circle cx="22" cy="24" r="5" fill="#FEF08A"/>
  <path d="M12 48l14-14 10 9 8-7 8 12H12z" fill="#15803D" fill-opacity="0.85"/>
</svg>"##;

fn build_folio_files() -> Node {
    let places = [
        ("place.home", "Home", false),
        ("place.docs", "Documents", false),
        ("place.projects", "Projects / wayflex", true),
        ("place.downloads", "Downloads", false),
        ("place.pictures", "Pictures", false),
        ("place.music", "Music", false),
        ("place.trash", "Trash", false),
    ];

    let entries = [
        ("item.0", "src", "Folder · 8 items", FOLDER_SVG, false),
        ("item.1", "examples", "Folder · 3 items", FOLDER_SVG, false),
        ("item.2", "docs", "Folder · Pages", FOLDER_SVG, false),
        ("item.3", "Cargo.toml", "TOML · 1.1 KB", CODE_SVG, false),
        (
            "item.4",
            "aero_bliss_glass_wallpaper_4k.png",
            "PNG · 3.8 MB",
            IMAGE_SVG,
            true,
        ),
        ("item.5", "layout.rs", "Rust · 11.4 KB", CODE_SVG, false),
        ("item.6", "skia.rs", "Rust · 26.2 KB", CODE_SVG, false),
        ("item.7", "tw.rs", "Rust · 20.7 KB", CODE_SVG, false),
        (
            "item.8",
            "krystal_north_star_reference_design.png",
            "PNG · 2.1 MB",
            IMAGE_SVG,
            false,
        ),
    ];

    col()
        .tw("w-full h-full bg-surface overflow-hidden")
        .children([
            // Folio Aero Header
            row()
                .tw("h-[48px] px-3 gap-2 items-center justify-between glass-dark border-b border-outline")
                .children([
                    row().tw("gap-2 items-center min-w-0 flex-1").children([
                        button("nav.back", "< Back").tw("px-3 py-1 rounded-md text-xs text-primary"),
                        button("nav.fwd", "Fwd >").tw("px-3 py-1 rounded-md text-xs text-primary"),
                        row()
                            .tw("flex-1 min-w-0 h-[30px] px-3 items-center rounded-md bg-white/15 border border-white/25")
                            .child(
                                text("/home/pedryvo/Documents/Projs/wayflex")
                                    .tw("text-xs font-mono text-on-accent truncate"),
                            ),
                    ]),
                    row().tw("gap-1 items-center shrink-0").children([
                        button("view.grid", "Wrap")
                            .tw("px-3 py-1 rounded-md bg-accent border-accent text-xs font-bold text-on-accent"),
                        button("view.list", "List").tw("px-3 py-1 rounded-md text-xs text-primary"),
                        button("view.preview", "Preview")
                            .tw("px-3 py-1 rounded-md text-xs text-primary"),
                    ]),
                ]),
            // 3-column Flexbox workspace
            row()
                .tw("flex-1 min-h-0 overflow-hidden")
                .children([
                    // Left Places sidebar
                    col()
                        .id("sidebar")
                        .tw("w-[205px] shrink-0 glass border-r border-outline p-3 gap-1")
                        .child(text("FAVORITES").tw("text-xs font-bold text-muted px-2 py-1"))
                        .children(places.into_iter().map(|(id, label, sel)| {
                            let cls = if sel {
                                "h-[32px] px-3 items-center rounded-lg bg-accent text-sm font-bold text-on-accent shadow-sm"
                            } else {
                                "h-[32px] px-3 items-center rounded-lg text-sm text-primary"
                            };
                            row()
                                .id(id)
                                .selected(sel)
                                .tw(cls)
                                .child(text(label).tw("truncate"))
                        })),
                    // Center flex-wrap file cards (NO CSS Grid!)
                    row()
                        .id("file_canvas")
                        .tw("flex-1 min-w-0 flex-wrap gap-3 p-4 overflow-y-auto items-start content-start")
                        .children(entries.into_iter().map(|(id, name, meta, svg, sel)| {
                            let card_cls = if sel {
                                "w-[172px] h-[126px] p-3 gap-2 items-center justify-center rounded-xl bg-[#E6F4FF] border-2 border-accent shadow-md"
                            } else {
                                "w-[172px] h-[126px] p-3 gap-2 items-center justify-center rounded-xl bg-card border border-outline shadow-sm"
                            };
                            col()
                                .id(id)
                                .selected(sel)
                                .tw(card_cls)
                                .children([
                                    icon_svg(svg, 48.0),
                                    text(name)
                                        .tw("w-full text-xs font-bold text-primary text-center truncate"),
                                    text(meta)
                                        .tw("w-full text-xs text-muted text-center truncate"),
                                ])
                        })),
                    // Right Quick Preview pane
                    col()
                        .id("preview_pane")
                        .tw("w-[255px] shrink-0 glass border-l border-outline p-4 gap-3")
                        .children([
                            text("QUICK PREVIEW").tw("text-xs font-bold text-muted"),
                            col()
                                .tw("h-[132px] items-center justify-center rounded-xl bg-card border border-outline shadow-sm p-3")
                                .child(icon_svg(IMAGE_SVG, 86.0)),
                            text("aero_bliss_glass_wallpaper_4k.png")
                                .tw("text-sm font-bold text-primary truncate"),
                            col()
                                .tw("gap-2 p-3 rounded-lg bg-panel border border-outline")
                                .children([
                                    meta_row("Kind", "PNG Image"),
                                    meta_row("Resolution", "3840 x 2160"),
                                    meta_row("Size", "3.8 MB"),
                                    meta_row("Color", "sRGB · 8-bit"),
                                ]),
                            spacer(),
                            row().tw("gap-2").children([
                                button("act.open", "Open")
                                    .tw("flex-1 py-2 rounded-lg bg-accent border-accent text-xs font-bold text-on-accent"),
                                button("act.copy", "Copy Path")
                                    .tw("flex-1 py-2 rounded-lg text-xs text-primary"),
                            ]),
                        ]),
                ]),
            // Status bar
            row()
                .tw("h-[28px] px-3 items-center justify-between bg-panel border-t border-outline text-xs text-muted")
                .children([
                    text("9 items · 1 selected (3.8 MB) · Pure Flexbox flex-wrap layout")
                        .tw("truncate"),
                    text("Space: Quick Preview").tw("font-mono shrink-0"),
                ]),
        ])
}

fn meta_row(label: &str, value: &str) -> Node {
    row().tw("items-center justify-between gap-2").children([
        text(label).tw("text-xs text-muted shrink-0"),
        text(value).tw("text-xs font-bold text-primary truncate"),
    ])
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let out_dir = std::env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("target/wayflex-examples"));
    std::fs::create_dir_all(&out_dir)?;

    let ui = build_folio_files();
    let layout = compute_layout(&ui, 1040.0, 620.0, 1.0);
    let hits = layout.hit_tree();
    let selected = hits.rect_of("item.4").expect("selected card hitbox");

    let mut painter = TinySkiaPainter::new();
    let pixmap = painter.paint(&layout, &ThemeTokens::frutiger_aero())?;
    let out_path = out_dir.join("folio_files_1x.png");
    pixmap.save_png(&out_path)?;
    println!(
        "Saved {} ({}x{}) | selected item.4=({:.0},{:.0} {:.0}x{:.0})",
        out_path.display(),
        pixmap.width(),
        pixmap.height(),
        selected.x,
        selected.y,
        selected.width,
        selected.height
    );
    Ok(())
}
