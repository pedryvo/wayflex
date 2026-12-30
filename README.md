<p align="center">
  <img src="assets/wayflex-logo.svg" alt="Wayflex Logo" width="136" height="136" />
</p>

<h1 align="center">Wayflex</h1>

<p align="center">
  <strong>Tailwind-inspired 100% pure-Flexbox UI layout and automatic hit-testing engine for Rust &amp; Wayland.</strong>
</p>

<p align="center">
  <a href="https://github.com/pedryvo/wayflex/actions/workflows/ci.yml">
    <img src="https://github.com/pedryvo/wayflex/actions/workflows/ci.yml/badge.svg" alt="CI" />
  </a>
  <a href="https://github.com/pedryvo/wayflex/releases">
    <img src="https://img.shields.io/github/v/release/pedryvo/wayflex?color=006EC9" alt="Release" />
  </a>
  <a href="https://pedryvo.github.io/wayflex/">
    <img src="https://img.shields.io/badge/Playground-GitHub%20Pages-0EA5E9?logo=githubpages&logoColor=white" alt="Interactive Playground" />
  </a>
  <a href="LICENSE">
    <img src="https://img.shields.io/badge/License-GPL--3.0--only-22C55E" alt="GPL-3.0-only" />
  </a>
  <img src="https://img.shields.io/badge/Rust-2024%20Edition-orange?logo=rust" alt="Rust 2024" />
</p>

---

## Why Wayflex?

[`taffy`](https://github.com/DioxusLabs/taffy) provides a battle-tested W3C layout algorithm, but building real Wayland compositors (e.g., [Smithay](https://github.com/Smithay/smithay)) or native Rust GUI apps directly on top of `taffy` requires repeating the same boilerplate everywhere: verbose nested `Style` structs, manual `NodeId` management, parent-relative to viewport-absolute coordinate accumulation, `overflow-hidden` clip-rect intersection, `scroll_y` propagation, fractional HiDPI pixel snapping, and front-to-back pointer hit-testing.

**Wayflex** packages that exact missing layer into a tiny, zero-bloat, **renderer-agnostic** crate:

- **100% Pure Flexbox — Zero CSS Grid:** Compiles `taffy` with `default-features = false, features = ["flexbox", "taffy_tree", "std"]`. CSS Grid tokens (`grid`, `grid-cols-*`, `col-span-*`, etc.) are explicitly rejected with `WayflexStyleError::GridNotSupported`.
- **Renderer-Agnostic by Design:** Zero dependency on `tiny-skia`, `cosmic-text`, `wgpu`, OpenGL, or any theme system. Only `taffy` + `thiserror` (with optional `serde`). Use it with Smithay render elements, OpenGL/GLES, Vulkan, `wgpu`, Skia, Cairo, or terminal UIs.
- **Tailwind-Inspired `.tw(...)` Parser + Typed Builders:** Write `row().tw("h-[48px] px-4 gap-3 items-center justify-between")` or mix layout utilities with your own renderer's visual tokens via `parse_tw_extract(...)`.
- **Generic `Node<T = ()>` + Pluggable `Measurer<T>`:** Attach your own widget/paint payload `T` to every node and plug in any intrinsic leaf measurer (`cosmic-text`, Pango, FreeType, images) via the `Measurer<T>` trait.
- **Viewport Coordinates, `content_rect`, `clip_rect`, HiDPI & `HitTree`:** Every `ComputedNode<T>` delivers absolute logical bounds, inner `content_rect` (border + padding inset), accumulated ancestor `clip_rect`, edge-snapped `PhysicalRect` (seam-free at `1.25×` / `1.5×` / `2.0×`), and a front-to-back `HitTree` (`hit_test`, `hit_all`, `scroll_target`).

Interactive browser playground & HitTree inspector: **[pedryvo.github.io/wayflex](https://pedryvo.github.io/wayflex/)**

---

## Quick Start

Add `wayflex` to your `Cargo.toml`:

```toml
[dependencies]
wayflex = { git = "https://github.com/pedryvo/wayflex", tag = "v0.2.0" }

# Optional serde support for FlexStyle, LayoutRect, PhysicalRect, HitTree:
# wayflex = { git = "https://github.com/pedryvo/wayflex", tag = "v0.2.0", features = ["serde"] }
```

### 1. Pure Flexbox Layout + HiDPI + Automatic `HitTree`

```rust
use wayflex::prelude::*;

let ui: Node = col()
    .tw("w-full h-full p-4 gap-3 overflow-hidden")
    .children([
        row()
            .id("header")
            .tw("h-[48px] px-4 items-center justify-between border-b")
            .children([
                div().id("title").tw("w-[180px] h-[24px]"),
                div().id("apply_btn").tw("w-[96px] h-[30px]"),
            ]),
        row()
            .tw("flex-1 min-h-0 gap-3 overflow-hidden")
            .children([
                col().id("sidebar").tw("w-[210px] shrink-0 h-full"),
                row()
                    .id("cards")
                    .tw("flex-1 min-w-0 flex-wrap gap-3 content-start overflow-y-auto")
                    .scroll_y(0.0)
                    .children([
                        div().id("card.0").tw("w-[160px] h-[96px]"),
                        div().id("card.1").tw("w-[160px] h-[96px]"),
                        div().id("card.2").tw("w-[160px] h-[96px]"),
                    ]),
            ]),
    ]);

let layout = compute_layout(&ui, 1024.0, 640.0, 1.5);
let hits = layout.hit_tree();

let apply = hits.rect_of("apply_btn").unwrap();
let apply_phys = layout.physical_rect(apply); // Edge-snapped 1.5x HiDPI pixels
assert_eq!(hits.hit_test(apply.x + 8.0, apply.y + 8.0), Some("apply_btn"));
assert_eq!(hits.scroll_target(400.0, 240.0), Some("cards"));
```

### 2. Plugging In Your Own Renderer & Text Measurer (`Node<T>` + `Measurer<T>`)

```rust
use wayflex::prelude::*;

#[derive(Clone, Default)]
struct MyWidget {
    text: Option<String>,
    visual_tokens: Vec<String>,
}

// Extract Wayflex Flexbox geometry while preserving your renderer's own tokens:
let (flex, custom_tokens) = parse_tw_extract("flex-1 min-w-0 px-4 glass rounded-xl bg-accent")?;
assert_eq!(custom_tokens, vec!["glass", "rounded-xl", "bg-accent"]);

// Implement `Measurer<MyWidget>` with cosmic-text, Pango, FreeType, etc.
// Then call `compute_layout_with_measurer(&tree, vw, vh, scale, &mut measurer)`.
```

---

## Architecture

```text
  Declarative Node<T> Tree (.tw(...) + typed Flexbox builders)
                        │
                        ▼
      Tailwind Pure-Flexbox Parser (src/tw.rs)
      ├─ Strict mode: parse_tw / apply_tw_strict
      ├─ Extract mode: parse_tw_extract (splits Flexbox vs custom renderer tokens)
      └─ Rejects CSS Grid everywhere (WayflexStyleError::GridNotSupported)
                        │
                        ▼
    Taffy 0.17 Flexbox Engine + Pluggable Measurer<T> (src/layout.rs)
    └─ Viewport coords, content_rect, clip_rect, scroll_y, HiDPI PhysicalRect
                        │
                        ▼
            HitTree (src/hit.rs)
            ├─ hit_test(x, y)       (front-to-back, clipped)
            ├─ hit_all(x, y)        (all stacked targets)
            ├─ scroll_target(x, y)  (topmost overflow-y-auto container)
            └─ rect_of / physical_rect_of
```

---

## Supported Tailwind Flexbox Utilities (v0.2)

| Category | Supported Classes |
| :--- | :--- |
| **Direction & Wrap** | `flex`, `hidden`, `flex-row`, `flex-col`, `flex-row-reverse`, `flex-col-reverse`, `flex-wrap`, `flex-nowrap`, `flex-wrap-reverse` |
| **Flex Ratio** | `flex-1`, `flex-auto`, `flex-initial`, `flex-none`, `grow`, `grow-0`, `shrink`, `shrink-0`, `basis-auto`, `basis-full`, `basis-1/2`, `basis-1/3`, `basis-2/3`, `basis-1/4`, `basis-3/4`, `basis-[Npx]`, `basis-[N%]`, `basis-*` |
| **Alignment** | `justify-start`, `justify-center`, `justify-end`, `justify-between`, `justify-around`, `justify-evenly`, `content-start`, `content-center`, `content-end`, `content-stretch`, `content-between`, `content-around`, `content-evenly`, `items-start`, `items-center`, `items-end`, `items-stretch`, `self-start`, `self-center`, `self-end`, `self-stretch` |
| **Gaps & Spacing** | `gap-*`, `gap-x-*`, `gap-y-*`, `gap-[Npx]`, `p-*`, `px-*`, `py-*`, `pt-*`, `pr-*`, `pb-*`, `pl-*`, `m-*`, `mx-*`, `my-*`, `mt-*`, `mr-*`, `mb-*`, `ml-*`, `mx-auto`, `my-auto` *(Tailwind `1 = 4px` scale, plus `px = 1px`)* |
| **Box Sizing & Borders** | `w-full`, `h-full`, `w-auto`, `h-auto`, `w-1/2..4/5`, `w-*`, `h-*`, `w-[Npx]`, `h-[Npx]`, `w-[N%]`, `h-[N%]`, `min-w-*`, `max-w-*`, `min-h-*`, `max-h-*`, `aspect-auto`, `aspect-square`, `aspect-video`, `border`, `border-0`, `border-2`, `border-4`, `border-t`, `border-r`, `border-b`, `border-l`, `border-[Npx]` |
| **Position & Overflow** | `relative`, `absolute`, `inset-0`, `inset-*`, `top-*`, `right-*`, `bottom-*`, `left-*`, `overflow-visible`, `overflow-hidden`, `overflow-y-auto`, `overflow-y-scroll` |
| **Rejected (by design)** | `grid`, `inline-grid`, `grid-cols-*`, `grid-rows-*`, `grid-flow-*`, `col-span-*`, `row-span-*`, `col-start-*`, `row-start-*`, `col-end-*`, `row-end-*`, `auto-cols-*`, `auto-rows-*` → `Err(WayflexStyleError::GridNotSupported)` |

---

## Running Checks & Examples

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo clippy --all-features --all-targets -- -D warnings
cargo test --all-targets
cargo test --all-features --all-targets
cargo test --doc
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps

cargo run --example wayland_shell
cargo run --example custom_measurer
cargo run --example responsive_wrap
```

---

## License

Wayflex is licensed under the **GNU General Public License v3.0 only** (`GPL-3.0-only`). See [LICENSE](LICENSE) for details.
