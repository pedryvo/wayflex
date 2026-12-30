//! # Wayflex
//!
//! Tailwind-inspired **100% pure-Flexbox** UI layout and automatic hit-testing engine
//! for Rust & Wayland (powered by `taffy` with Flexbox-only features).
//!
//! `wayflex` is intentionally **renderer-agnostic**: it computes exact W3C Flexbox
//! coordinates, content boxes, ancestor overflow clip rectangles, HiDPI edge-snapped
//! physical bounds, and front-to-back pointer hit-testing (`HitTree`), while letting
//! your compositor or app render with whatever graphics backend you choose (OpenGL/GLES,
//! Vulkan, `wgpu`, `tiny-skia`, Cairo, Smithay render elements, or terminal UIs).
//!
//! ## Quick Start
//!
//! ```rust
//! use wayflex::prelude::*;
//!
//! let ui: Node = col()
//!     .tw("w-full h-full p-4 gap-3")
//!     .children([
//!         row()
//!             .id("header")
//!             .tw("h-[48px] px-4 items-center justify-between")
//!             .children([
//!                 div().id("title").tw("w-[180px] h-[24px]"),
//!                 div().id("apply_btn").tw("w-[96px] h-[30px]"),
//!             ]),
//!         row()
//!             .tw("flex-1 min-h-0 gap-3")
//!             .children([
//!                 col().id("sidebar").tw("w-[210px] shrink-0 h-full"),
//!                 row().id("workspace").tw("flex-1 min-w-0 flex-wrap gap-3 content-start"),
//!             ]),
//!     ]);
//!
//! let layout = compute_layout(&ui, 1000.0, 600.0, 1.5);
//! let hits = layout.hit_tree();
//!
//! let apply = hits.rect_of("apply_btn").expect("apply button rect");
//! assert_eq!(hits.hit_test(apply.x + 10.0, apply.y + 10.0), Some("apply_btn"));
//! assert_eq!(layout.physical_size(), (1500, 900));
//! ```

pub mod hit;
pub mod layout;
pub mod node;
pub mod style;
pub mod tw;

/// Convenient prelude exporting the core `wayflex` types and builders.
pub mod prelude {
    pub use crate::hit::{HitEntry, HitTree};
    pub use crate::layout::{
        AvailableSpace, ComputedLayout, ComputedNode, LayoutRect, Measurer, NoopMeasurer,
        PhysicalRect, compute_layout, compute_layout_with_measurer,
    };
    pub use crate::node::{Node, col, div, leaf, row, spacer};
    pub use crate::style::{
        AlignContent, AlignItems, AlignSelf, Dim, Edges, FlexDirection, FlexStyle, FlexWrap,
        JustifyContent, OverflowMode, PositionMode,
    };
    pub use crate::tw::{
        WayflexStyleError, apply_tw, apply_tw_strict, is_grid_class, parse_tw, parse_tw_extract,
    };
}

#[cfg(test)]
mod tests {
    use crate::prelude::*;

    #[test]
    fn rejects_css_grid_classes_strictly() {
        for grid_cls in [
            "grid",
            "inline-grid",
            "grid-cols-3",
            "col-span-2",
            "grid-rows-2",
            "row-span-3",
            "grid-flow-col",
        ] {
            let err = parse_tw(grid_cls).expect_err("CSS Grid must be rejected");
            assert_eq!(err, WayflexStyleError::GridNotSupported(grid_cls.into()));

            let err2 = parse_tw_extract(&format!("flex-1 {grid_cls} custom-glass"))
                .expect_err("CSS Grid must be rejected even in extract mode");
            assert_eq!(err2, WayflexStyleError::GridNotSupported(grid_cls.into()));
        }
    }

    #[test]
    fn parses_tailwind_flexbox_utilities_and_extracts_custom_tokens() {
        let (style, extras) = parse_tw_extract(
            "flex flex-col flex-wrap flex-1 gap-3 px-4 py-2 w-[240px] h-full border-2 \
             content-start items-center justify-between overflow-hidden \
             bg-surface glass rounded-xl hover:bg-accent",
        )
        .expect("valid Flexbox utilities with renderer extras");

        assert_eq!(style.direction, FlexDirection::Column);
        assert_eq!(style.wrap, FlexWrap::Wrap);
        assert_eq!(style.flex_grow, 1.0);
        assert_eq!(style.gap_x, 12.0);
        assert_eq!(style.padding.left, 16.0);
        assert_eq!(style.padding.top, 8.0);
        assert_eq!(style.width, Dim::Px(240.0));
        assert_eq!(style.height, Dim::Percent(1.0));
        assert_eq!(style.border, Edges::all(2.0));
        assert_eq!(style.align_content, Some(AlignContent::Start));
        assert_eq!(style.align_items, Some(AlignItems::Center));
        assert_eq!(style.justify_content, Some(JustifyContent::SpaceBetween));
        assert_eq!(style.overflow, OverflowMode::Hidden);
        assert_eq!(
            extras,
            vec!["bg-surface", "glass", "rounded-xl", "hover:bg-accent"]
        );
    }

    #[test]
    fn flexbox_layout_and_hit_testing_with_overflow_clipping_and_scroll() {
        let tree: Node = col().tw("w-full h-full").children([
            row()
                .id("header")
                .tw("h-[48px] px-4 items-center justify-between")
                .children([
                    div().id("title").tw("w-[160px] h-[24px]"),
                    div().id("close_btn").tw("w-[80px] h-[30px]"),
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

        // `scrolled_out_item` was scrolled above the container clip rect, so clicking inside
        // the header must NOT hit `scrolled_out_item`.
        assert_ne!(hits.hit_test(300.0, 20.0), Some("scrolled_out_item"));

        // `scroll_target` inside the scroll container returns `"scroll_list"`.
        assert_eq!(hits.scroll_target(300.0, 200.0), Some("scroll_list"));
    }

    #[test]
    fn flex_wrap_lays_out_multi_row_cards_without_css_grid() {
        let mut container: Node = row().tw("w-full flex-wrap gap-3 p-3 content-start");
        for i in 0..6 {
            container = container.child(div().id(format!("card_{i}")).tw("w-[120px] h-[80px]"));
        }
        let layout = compute_layout(&container, 420.0, 300.0, 1.0);
        let c0 = layout.find_by_id("card_0").unwrap().rect;
        let c2 = layout.find_by_id("card_2").unwrap().rect;
        let c3 = layout.find_by_id("card_3").unwrap().rect;

        assert!((c0.y - c2.y).abs() < 0.5, "cards 0..2 share row 1");
        assert!(
            (c3.y - (c0.y + 80.0 + 12.0)).abs() < 0.5,
            "card 3 wraps to row 2 with exact 12px gap"
        );
        assert!((c3.x - c0.x).abs() < 0.5, "card 3 aligns with row 1 left");
    }

    #[test]
    fn custom_payload_and_pluggable_measurer_work_end_to_end() {
        #[derive(Debug, Clone, Default)]
        struct Label(&'static str);

        struct MonospaceMeasurer {
            char_w: f32,
            line_h: f32,
        }

        impl Measurer<Label> for MonospaceMeasurer {
            fn measure(
                &mut self,
                data: &Label,
                _known_w: Option<f32>,
                _known_h: Option<f32>,
                available_w: AvailableSpace,
                _available_h: AvailableSpace,
            ) -> (f32, f32) {
                let natural = data.0.chars().count() as f32 * self.char_w;
                let w = match available_w {
                    AvailableSpace::Definite(max_w) => natural.min(max_w),
                    AvailableSpace::MinContent | AvailableSpace::MaxContent => natural,
                };
                (w, self.line_h)
            }
        }

        let tree = row()
            .tw("w-[200px] h-[40px] p-2 gap-2 items-center border")
            .children([
                leaf(Label("Wayflex")).id("lbl_short"),
                leaf(Label("ExtraLongTextThatGetsConstrained"))
                    .id("lbl_long")
                    .tw("flex-1 min-w-0"),
            ]);

        let mut measurer = MonospaceMeasurer {
            char_w: 8.0,
            line_h: 18.0,
        };
        let layout = compute_layout_with_measurer(&tree, 200.0, 40.0, 1.25, &mut measurer);

        let short = layout.find_by_id("lbl_short").unwrap();
        assert_eq!(short.data.0, "Wayflex");
        assert!((short.rect.width - 56.0).abs() < 0.5);

        let long = layout.find_by_id("lbl_long").unwrap();
        // Remaining width = 200 - 2 (border) - 16 (padding) - 8 (gap) - 56 = 118px
        assert!((long.rect.width - 118.0).abs() < 0.5);

        // Content rect of root excludes 1px border + 8px padding on each side
        assert!((layout.root.content_rect.x - 9.0).abs() < 0.1);
        assert!((layout.root.content_rect.width - 182.0).abs() < 0.1);
    }

    #[test]
    fn fractional_hidpi_snapping_avoids_seams_between_siblings() {
        let tree: Node = row().tw("w-full h-[100px]").children([
            div().id("a").tw("w-1/3 h-full"),
            div().id("b").tw("flex-1 h-full"),
        ]);
        let layout = compute_layout(&tree, 500.0, 100.0, 1.5);
        let pa = layout.physical_rect(layout.find_by_id("a").unwrap().rect);
        let pb = layout.physical_rect(layout.find_by_id("b").unwrap().rect);
        assert_eq!(pa.x + pa.width as i32, pb.x);
        assert_eq!(pa.width + pb.width, 750);
    }
}
