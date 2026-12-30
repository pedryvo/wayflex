//! # Wayflex
//!
//! Tailwind-inspired **pure-Flexbox** UI layout, automatic hit-testing, and tactile glass
//! rendering engine for Rust & Wayland (powered by `taffy` with Flexbox-only features).
//!
//! ## Quick Start
//!
//! ```rust
//! use wayflex::prelude::*;
//!
//! let ui = col()
//!     .tw("w-full h-full bg-surface p-4 gap-3")
//!     .children([
//!         row()
//!             .tw("h-[44px] px-3 items-center justify-between glass-dark rounded-lg")
//!             .children([
//!                 text("Wayflex").tw("text-lg font-bold text-on-accent"),
//!                 button("apply", "Apply").tw("bg-accent text-on-accent px-4 py-1 rounded-md"),
//!             ]),
//!         row()
//!             .tw("flex-1 gap-3")
//!             .children([
//!                 col().id("sidebar").tw("w-[200px] shrink-0 glass rounded-lg p-3 gap-2"),
//!                 col().id("content").tw("flex-1 bg-card border border-outline rounded-lg p-4"),
//!             ]),
//!     ]);
//!
//! let layout = compute_layout(&ui, 800.0, 500.0, 1.0);
//! let hits = layout.hit_tree();
//! assert!(hits.rect_of("apply").is_some());
//! ```

pub mod hit;
pub mod layout;
pub mod node;
pub mod paint;
pub mod style;
pub mod theme;
pub mod tw;

/// Convenient prelude exporting the most common `wayflex` types and builders.
pub mod prelude {
    pub use crate::hit::{HitEntry, HitTree};
    pub use crate::layout::{
        ComputedLayout, ComputedNode, LayoutRect, compute_layout, compute_layout_with_fonts,
    };
    pub use crate::node::{
        Node, NodeKind, button, col, div, icon_svg, progress, row, spacer, text,
    };
    pub use crate::paint::WayflexPainter;
    #[cfg(feature = "skia")]
    pub use crate::paint::{PaintError, TinySkiaPainter};
    pub use crate::style::{
        AlignContent, AlignItems, AlignSelf, ColorRef, Dim, Edges, FlexDirection, FlexWrap,
        JustifyContent, NodeInteraction, OverflowMode, PositionMode, ShadowLevel, StyleSet,
        SurfaceMaterial, TextAlign, WayflexStyle,
    };
    pub use crate::theme::{Rgba, ThemeParseError, ThemeTokens};
    pub use crate::tw::{WayflexStyleError, apply_tw, apply_tw_strict, parse_tw};
}

#[cfg(test)]
mod tests {
    use crate::prelude::*;

    #[test]
    fn rejects_css_grid_classes_strictly() {
        for grid_cls in [
            "grid",
            "grid-cols-3",
            "col-span-2",
            "grid-rows-2",
            "row-span-3",
        ] {
            let err = parse_tw(grid_cls).expect_err("CSS Grid must be rejected");
            assert_eq!(err, WayflexStyleError::GridNotSupported(grid_cls.into()));
        }
    }

    #[test]
    fn parses_tailwind_flexbox_and_state_classes() {
        let set = parse_tw(
            "flex flex-col flex-wrap flex-1 gap-3 px-4 py-2 w-[240px] h-full rounded-lg glass \
             border border-outline text-sm font-bold truncate \
             hover:bg-accent/25 active:opacity-80 selected:border-accent",
        )
        .expect("valid pure-flexbox utilities");

        assert_eq!(set.base.direction, FlexDirection::Column);
        assert_eq!(set.base.wrap, FlexWrap::Wrap);
        assert_eq!(set.base.flex_grow, 1.0);
        assert_eq!(set.base.gap_x, 12.0);
        assert_eq!(set.base.padding.left, 16.0);
        assert_eq!(set.base.padding.top, 8.0);
        assert_eq!(set.base.width, Dim::Px(240.0));
        assert_eq!(set.base.height, Dim::Percent(1.0));
        assert_eq!(set.base.corner_radius, 10.0);
        assert_eq!(set.base.material, SurfaceMaterial::Glass);
        assert!(set.base.truncate);

        let hovered = set.resolve(NodeInteraction {
            hovered: true,
            pressed: false,
            selected: true,
        });
        assert!(hovered.background.is_some());
        assert_eq!(hovered.border_color, Some(ColorRef::Accent));
    }

    #[test]
    fn flexbox_layout_and_hit_testing_with_overflow_clipping() {
        let tree = col().tw("w-full h-full bg-surface").children([
            row()
                .id("header")
                .tw("h-[48px] px-4 items-center justify-between")
                .children([
                    text("Krate").tw("text-lg font-bold"),
                    button("close_btn", "Close").tw("w-[80px] h-[30px]"),
                ]),
            row().tw("flex-1 min-h-0 overflow-hidden").children([
                col().id("sidebar").tw("w-[200px] shrink-0 h-full"),
                col()
                    .id("scroll_list")
                    .tw("flex-1 h-full overflow-y-auto")
                    .scroll_y(120.0)
                    .children([
                        div().id("scrolled_out_item").tw("h-[60px] w-full"),
                        div().id("visible_item").tw("h-[100px] w-full"),
                    ]),
            ]),
        ]);

        let layout = compute_layout(&tree, 1000.0, 600.0, 1.5);
        assert_eq!(layout.physical_size(), (1500, 900));

        let hits = layout.hit_tree();
        let close_rect = hits.rect_of("close_btn").expect("close_btn rect");
        assert!(close_rect.x > 880.0);
        assert_eq!(
            hits.hit_test(close_rect.x + 10.0, close_rect.y + 10.0),
            Some("close_btn")
        );

        // `scrolled_out_item` was scrolled above the container clip rect so clicking its old
        // coordinates inside the header must NOT hit `scrolled_out_item`.
        assert_ne!(hits.hit_test(300.0, 20.0), Some("scrolled_out_item"));

        // `scroll_target` inside the scroll container returns `"scroll_list"`.
        assert_eq!(hits.scroll_target(300.0, 200.0), Some("scroll_list"));
    }

    #[test]
    fn flex_wrap_lays_out_multi_row_cards_without_css_grid() {
        let mut container = row().tw("w-full flex-wrap gap-3 p-3");
        for i in 0..6 {
            container = container.child(div().id(format!("card_{i}")).tw("w-[120px] h-[80px]"));
        }
        // Width 420px fits 3 cards per row: 12 + 120 + 12 + 120 + 12 + 120 + 12 = 408px
        let layout = compute_layout(&container, 420.0, 300.0, 1.0);
        let c0 = layout.find_by_id("card_0").unwrap().rect;
        let c2 = layout.find_by_id("card_2").unwrap().rect;
        let c3 = layout.find_by_id("card_3").unwrap().rect;

        assert!((c0.y - c2.y).abs() < 0.5, "cards 0..2 share row 1");
        assert!(c3.y > c0.y + 80.0, "card 3 wraps cleanly to row 2");
        assert!((c3.x - c0.x).abs() < 0.5, "card 3 aligns with row 1 left");
    }

    #[test]
    fn inherits_parent_typography_like_css() {
        let ui = row()
            .tw("w-[300px] h-[48px] text-xs font-bold text-on-accent")
            .child(button("apply", "Apply").tw("bg-accent"));
        let layout = compute_layout(&ui, 300.0, 48.0, 1.0);
        let btn = layout.find_by_id("apply").expect("button node");
        let label = btn.children.first().expect("label child");
        assert_eq!(label.style.text_color, Some(ColorRef::TextOnAccent));
        assert_eq!(label.style.effective_font_size(), 11.0);
        assert!(label.style.effective_font_bold());
    }

    #[test]
    fn krystal_toml_theme_loading_works_for_aero_and_metro() {
        let metro_toml = r##"
            name = "Metro Slate"
            preset = "metro"
            [colors]
            surface = "#1D1D1D"
            accent = "#006EC9"
            text = "#FFFFFF"
        "##;
        let tokens = ThemeTokens::from_krystal_toml(metro_toml).expect("parse Krystal metro TOML");
        assert!(tokens.flat_mode);
        assert_eq!(tokens.radius_scale, 0.0);
        assert_eq!(tokens.accent, Rgba::rgb(0, 110, 201));
    }

    #[cfg(feature = "skia")]
    #[test]
    fn tiny_skia_painter_renders_all_themes_and_hidpi_scales() {
        let icon = include_str!("../assets/wayflex-logo.svg");
        let ui = col()
            .tw("w-full h-full bg-surface p-4 gap-3")
            .children([
                row()
                    .tw("h-[44px] px-3 gap-2 items-center justify-between glass-dark rounded-lg shadow-md")
                    .children([
                        row().tw("gap-2 items-center").children([
                            icon_svg(icon, 24.0),
                            text("Wayflex Pure Flexbox").tw("text-lg font-bold text-on-accent"),
                        ]),
                        button("ok", "Apply").tw("bg-accent text-on-accent px-4 py-1 rounded-md"),
                    ]),
                row()
                    .tw("flex-1 gap-3")
                    .children([
                        col()
                            .tw("w-[180px] shrink-0 glass rounded-lg p-3 gap-2 border border-outline")
                            .children([
                                text("FAVORITES").tw("text-xs font-bold text-muted"),
                                text("VeryLongDirectoryNameThatMustEllipsizeCleanlyWithoutOverflow")
                                    .tw("text-sm text-primary truncate"),
                            ]),
                        col()
                            .tw("flex-1 bg-card border border-outline rounded-lg p-4 gap-3 shadow-sm")
                            .children([
                                text("Volume").tw("text-sm font-bold text-primary"),
                                progress(0.74).tw("w-full h-2 rounded-full"),
                            ]),
                    ]),
            ]);

        let mut painter = TinySkiaPainter::new();
        let themes = [
            ThemeTokens::frutiger_aero(),
            ThemeTokens::dark_aero(),
            ThemeTokens::metro(),
            ThemeTokens::plastik(),
        ];

        for tokens in &themes {
            for scale in [1.0_f32, 1.5_f32] {
                let layout = compute_layout(&ui, 640.0, 380.0, scale);
                let pixmap = painter.paint(&layout, tokens).expect("paint pixmap");
                assert_eq!(pixmap.width(), (640.0 * scale).round() as u32);
                assert_eq!(pixmap.height(), (380.0 * scale).round() as u32);
                assert!(pixmap.data().iter().any(|&b| b != 0));
            }
        }
    }
}
