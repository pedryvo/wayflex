<p align="center">
  <img src="assets/wayflex-logo.svg" alt="Wayflex Logo" width="148" height="148" />
</p>

<h1 align="center">Wayflex</h1>

<p align="center">
  <strong>Tailwind-inspired pure-Flexbox UI layout, automatic hit-testing, and tactile glass rendering engine for Rust &amp; Wayland.</strong>
</p>

<p align="center">
  <a href="https://github.com/pedryvo/wayflex/actions/workflows/ci.yml">
    <img src="https://github.com/pedryvo/wayflex/actions/workflows/ci.yml/badge.svg" alt="CI" />
  </a>
  <a href="https://github.com/pedryvo/wayflex/releases">
    <img src="https://img.shields.io/github/v/release/pedryvo/wayflex?include_prereleases&color=006EC9" alt="Release" />
  </a>
  <a href="https://pedryvo.github.io/wayflex/">
    <img src="https://img.shields.io/badge/Playground-GitHub%20Pages-0EA5E9?logo=githubpages&logoColor=white" alt="GitHub Pages Playground" />
  </a>
  <a href="LICENSE">
    <img src="https://img.shields.io/badge/License-GPL--3.0--only-22C55E" alt="GPL-3.0-only" />
  </a>
  <img src="https://img.shields.io/badge/Rust-2024%20Edition-orange?logo=rust" alt="Rust 2024" />
</p>

---

## Why Wayflex?

Building native Wayland compositors (like [Smithay](https://github.com/Smithay/smithay)) and custom Wayland desktop apps often forces you to calculate every pixel coordinate, text wrap, clip region, and pointer hitbox by hand — leading to subtle HiDPI misalignments and overlapping text.

**Wayflex** eliminates manual pixel math with a single, razor-sharp mental model:

- **100% Pure Flexbox — Zero CSS Grid:** Built directly on [`taffy`](https://github.com/DioxusLabs/taffy) (`default-features = false, features = ["flexbox", "taffy_tree", "std"]`). CSS Grid classes (`grid`, `grid-cols-*`, `col-span-*`, etc.) are intentionally rejected with `WayflexStyleError::GridNotSupported`.
- **Tailwind-Inspired `.tw(...)` API + Fluent Rust Builders:** Compose layouts with familiar utilities (`flex-row`, `flex-col`, `flex-wrap`, `flex-1`, `gap-3`, `px-4`, `glass`, `bevel`, `rounded-xl`, `truncate`, `hover:bg-accent/25`) or typed builder methods.
- **Exact `cosmic-text` Measurement & Auto-Ellipsis:** Text leaves are measured with real `cosmic-text` shaping during layout, inherit CSS typography (`text-*`, `font-*`) from parent containers, and automatically ellipsize (`…`) when `.tw("truncate")` is set.
- **Automatic `HitTree` with Clipping & Scroll Support:** Every `.id("...")` node gets front-to-back pointer hit-testing (`hit_test(x, y)`, `hit_all(x, y)`, `scroll_target(x, y)`) derived from the exact laid-out rectangles — respecting `overflow-hidden` and `overflow-y-auto`.
- **Tactile Glass, Aero, Dark Aero, Plastik & Sharp Metro Themes:** Built-in `TinySkiaPainter` (optional `skia` feature, enabled by default) renders HiDPI (`1.0×`, `1.25×`, `1.5×`, `2.0×`) Frutiger Aero glass sheens, bevels, soft layered shadows, SVG icons (`resvg` with caching), and crisp `0px` Windows 8 Metro surfaces — plus hot-reloadable TOML compatibility with [Krystal](https://github.com/pedryvo/krystal).

---

## Live Rendered Previews (Generated Directly by `wayflex`)

> Every screenshot below was rendered directly from pure-Flexbox `wayflex` node trees via `TinySkiaPainter` — zero HTML, zero CSS Grid, zero manual pixel placement.

| Frutiger Aero Control Dashboard (`1.5×` HiDPI) | Sharp Metro Theme (`0px`, same `Node` tree) |
| :---: | :---: |
| ![Frutiger Aero Dashboard](docs/pages/previews/aero_dashboard.png) | ![Metro Dashboard](docs/pages/previews/metro_dashboard.png) |

| Folio 3-Column File Manager (`flex-wrap` + `truncate`) | Floating Quick Settings (`flex-wrap` 2×3 + `HitTree`) |
| :---: | :---: |
| ![Folio File Manager](docs/pages/previews/folio_files.png) | ![Quick Settings Popover](docs/pages/previews/quick_settings.png) |

Interactive browser playground & docs: **[pedryvo.github.io/wayflex](https://pedryvo.github.io/wayflex/)**

---

## Quick Start

Add `wayflex` to your `Cargo.toml`:

```toml
[dependencies]
wayflex = { git = "https://github.com/pedryvo/wayflex", tag = "v0.1.0" }

# Headless layout + HitTree only (no tiny-skia / cosmic-text / resvg):
# wayflex = { git = "https://github.com/pedryvo/wayflex", tag = "v0.1.0", default-features = false }
```

Build a pure-Flexbox layout, query hitboxes, and render to a HiDPI pixmap:

```rust
use wayflex::prelude::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let ui = col()
        .tw("w-full h-full bg-surface p-4 gap-3")
        .children([
            row()
                .tw("h-[48px] px-4 items-center justify-between glass-dark rounded-xl shadow-md")
                .children([
                    text("Wayflex").tw("text-lg font-bold text-on-accent"),
                    button("btn.apply", "Apply")
                        .tw("bg-accent border-accent text-on-accent text-xs font-bold px-4 py-1"),
                ]),
            row()
                .tw("flex-1 min-h-0 gap-3")
                .children([
                    col()
                        .id("sidebar")
                        .tw("w-[200px] shrink-0 glass border border-outline rounded-xl p-3 gap-2")
                        .child(text("Navigation").tw("text-xs font-bold text-muted")),
                    row()
                        .id("cards")
                        .tw("flex-1 min-w-0 flex-wrap gap-3 content-start")
                        .children([
                            col()
                                .id("card.a")
                                .tw("w-[220px] grow bg-card border border-outline rounded-xl p-4 gap-2")
                                .children([
                                    text("Pure Flexbox").tw("text-sm font-bold text-primary"),
                                    progress(0.75).tw("w-full h-2 rounded-full"),
                                ]),
                            col()
                                .id("card.b")
                                .tw("w-[220px] grow bg-card border border-outline rounded-xl p-4 gap-2")
                                .children([
                                    text("Automatic HitTree").tw("text-sm font-bold text-primary"),
                                    progress(0.92).tw("w-full h-2 rounded-full"),
                                ]),
                        ]),
                ]),
        ]);

    // 1. Compute W3C pure-Flexbox layout at 1.5x HiDPI
    let layout = compute_layout(&ui, 840.0, 480.0, 1.5);

    // 2. Query hitboxes (front-to-back, clipped to overflow containers)
    let hits = layout.hit_tree();
    if let Some(rect) = hits.rect_of("btn.apply") {
        assert_eq!(hits.hit_test(rect.x + 8.0, rect.y + 8.0), Some("btn.apply"));
    }

    // 3. Paint with any ThemeTokens preset (frutiger_aero / dark_aero / metro / plastik)
    let mut painter = TinySkiaPainter::new();
    let pixmap = painter.paint(&layout, &ThemeTokens::frutiger_aero())?;
    pixmap.save_png("wayflex_preview.png")?;
    Ok(())
}
```

---

## Architecture

```text
  Declarative Node Tree (.tw(...) + typed builders)
                        │
                        ▼
        Tailwind Pure-Flexbox Parser (src/tw.rs)
        └─ Explicitly rejects CSS Grid (GridNotSupported)
                        │
                        ▼
     Taffy 0.17 Flexbox Engine + cosmic-text Measure (src/layout.rs)
     └─ HiDPI scaling, CSS typography cascade, overflow clipping
                        │
          ┌─────────────┴─────────────┐
          ▼                           ▼
   HitTree (src/hit.rs)      WayflexPainter (src/paint/)
   • hit_test(x, y)          • TinySkiaPainter (Aero Glass, Bevel, Metro)
   • hit_all(x, y)           • cosmic-text + exact ellipsis truncation
   • scroll_target(x, y)     • resvg cached SVG icon rasterizer
```

---

## Utility Reference (v0.1 — 100% Pure Flexbox)

| Category | Supported Classes |
| :--- | :--- |
| **Direction & Wrap** | `flex`, `hidden`, `flex-row`, `flex-col`, `flex-row-reverse`, `flex-col-reverse`, `flex-wrap`, `flex-nowrap`, `flex-wrap-reverse` |
| **Flex & Sizing Ratio** | `flex-1`, `flex-auto`, `flex-initial`, `flex-none`, `grow`, `grow-0`, `shrink`, `shrink-0`, `basis-auto`, `basis-full`, `basis-1/2`, `basis-1/3`, `basis-1/4`, `basis-[Npx]`, `basis-[N%]` |
| **Alignment** | `justify-start`, `justify-center`, `justify-end`, `justify-between`, `justify-around`, `justify-evenly`, `content-start`, `content-center`, `content-end`, `content-stretch`, `content-between`, `content-around`, `content-evenly`, `items-start`, `items-center`, `items-end`, `items-stretch`, `self-start`, `self-center`, `self-end`, `self-stretch` |
| **Gaps & Spacing** | `gap-*`, `gap-x-*`, `gap-y-*`, `gap-[Npx]`, `p-*`, `px-*`, `py-*`, `pt-*`, `pr-*`, `pb-*`, `pl-*`, `m-*`, `mx-*`, `my-*`, `mt-*`, `mr-*`, `mb-*`, `ml-*`, `mx-auto`, `my-auto` *(Tailwind `1 = 4px` scale)* |
| **Dimensions** | `w-full`, `h-full`, `w-auto`, `h-auto`, `w-1/2`, `w-1/3`, `w-2/3`, `w-1/4`, `w-3/4`, `w-*`, `h-*`, `w-[Npx]`, `h-[Npx]`, `w-[N%]`, `h-[N%]`, `min-w-*`, `max-w-*`, `min-h-*`, `max-h-*` |
| **Position & Clip** | `relative`, `absolute`, `inset-0`, `top-*`, `right-*`, `bottom-*`, `left-*`, `overflow-visible`, `overflow-hidden`, `overflow-y-auto` |
| **Surfaces & Colors** | `bg-surface`, `bg-panel`, `bg-card`, `bg-accent`, `bg-accent-bright`, `bg-transparent`, `bg-white`, `bg-black`, `bg-[#RRGGBB]`, `bg-[#RRGGBBAA]`, `bg-<token>/<0..100>`, `bg-gradient-aero`, `glass`, `glass-dark`, `bevel`, `opacity-0..100` |
| **Borders, Radii, Shadows** | `border`, `border-2`, `border-0`, `border-t`, `border-r`, `border-b`, `border-l`, `border-outline`, `border-accent`, `border-[#RRGGBB]`, `rounded-none`, `rounded-sm`, `rounded-md`, `rounded-lg`, `rounded-xl`, `rounded-2xl`, `rounded-full`, `rounded-[Npx]`, `shadow-none`, `shadow-sm`, `shadow-md`, `shadow-lg` |
| **Typography** | `text-xs`, `text-sm`, `text-base`, `text-lg`, `text-xl`, `text-2xl`, `text-primary`, `text-muted`, `text-on-accent`, `text-accent`, `text-[#RRGGBB]`, `font-normal`, `font-medium`, `font-semibold`, `font-bold`, `font-sans`, `font-mono`, `text-left`, `text-center`, `text-right`, `truncate` |
| **State Modifiers** | `hover:*`, `active:*`, `selected:*` (e.g., `hover:bg-accent/20`, `selected:border-accent`) |
| **Rejected (by design)** | `grid`, `grid-cols-*`, `grid-rows-*`, `col-span-*`, `row-span-*`, `col-start-*`, `row-start-*` → `Err(WayflexStyleError::GridNotSupported)` |

---

## Running the Examples & Checks

```bash
# Format, lint (with and without `skia` feature), and run all unit + doc tests
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo clippy --no-default-features --all-targets -- -D warnings
cargo test --all-targets
cargo test --doc

# Render all example PNGs into target/wayflex-examples/
cargo run --example aero_dashboard
cargo run --example folio_files
cargo run --example quick_settings
```

---

## Krystal TOML Theme Compatibility

`ThemeTokens::from_krystal_toml(...)` loads theme manifests directly from [Krystal](https://github.com/pedryvo/krystal):

```rust
use wayflex::prelude::*;

let tokens = ThemeTokens::from_krystal_toml(r##"
    name = "Metro Cobalt"
    preset = "metro"
    [colors]
    surface = "#1D1D1D"
    accent = "#006EC9"
    text = "#F8FAFC"
"##)?;
assert!(tokens.flat_mode);
assert_eq!(tokens.radius_scale, 0.0);
```

---

## License

Wayflex is licensed under the **GNU General Public License v3.0 only** (`GPL-3.0-only`). See [LICENSE](LICENSE) for full details.
