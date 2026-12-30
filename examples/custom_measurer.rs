//! Wayflex Example 2: Generic `Node<T>` Payload + Pluggable `Measurer<T>`
//!
//! Shows how a renderer (e.g., Smithay + OpenGL, `wgpu`, `tiny-skia`, or a custom
//! compositor) attaches its own visual tokens via `parse_tw_extract` and plugs in
//! a custom text/widget `Measurer<T>` without coupling `wayflex` to any renderer.

use wayflex::prelude::*;

#[derive(Debug, Clone, Default)]
struct WidgetData {
    label: Option<String>,
    renderer_tokens: Vec<String>,
}

/// Example intrinsic text measurer (replace with `cosmic-text`, Pango, or FreeType).
struct CharGridMeasurer {
    glyph_w: f32,
    line_h: f32,
}

impl Measurer<WidgetData> for CharGridMeasurer {
    fn measure(
        &mut self,
        data: &WidgetData,
        _known_w: Option<f32>,
        _known_h: Option<f32>,
        available_w: AvailableSpace,
        _available_h: AvailableSpace,
    ) -> (f32, f32) {
        let Some(text) = &data.label else {
            return (0.0, 0.0);
        };
        let natural = text.chars().count() as f32 * self.glyph_w;
        let width = match available_w {
            AvailableSpace::Definite(max_w) => natural.min(max_w),
            AvailableSpace::MinContent | AvailableSpace::MaxContent => natural,
        };
        (width, self.line_h)
    }
}

/// Helper showing how an application splits `wayflex` Flexbox tokens from its own visual tokens.
fn styled_box(
    id: &str,
    classes: &str,
    label: Option<&str>,
) -> Result<Node<WidgetData>, WayflexStyleError> {
    let (flex_style, custom_tokens) = parse_tw_extract(classes)?;
    Ok(leaf(WidgetData {
        label: label.map(str::to_string),
        renderer_tokens: custom_tokens.into_iter().map(str::to_string).collect(),
    })
    .id(id)
    .style(flex_style))
}

fn main() -> Result<(), WayflexStyleError> {
    let header = styled_box(
        "header",
        "w-full h-[48px] px-4 gap-3 items-center justify-between border-b glass-dark shadow-md",
        None,
    )?
    .children([
        styled_box(
            "title",
            "flex-1 min-w-0 text-base font-bold text-white truncate",
            Some("Smithay Compositor Control Panel — Wayflex Pure Flexbox"),
        )?,
        styled_box(
            "btn.apply",
            "px-4 py-2 shrink-0 bg-accent rounded-md text-white",
            Some("Apply"),
        )?,
    ]);

    let mut measurer = CharGridMeasurer {
        glyph_w: 8.0,
        line_h: 20.0,
    };
    let layout = compute_layout_with_measurer(&header, 420.0, 48.0, 1.0, &mut measurer);

    layout.root.visit(&mut |node| {
        if let Some(id) = &node.id {
            println!(
                "{:<12} rect=({:5.1},{:4.1} {:5.1}x{:4.1}) content=({:5.1},{:4.1} {:5.1}x{:4.1}) custom_tokens={:?}",
                id,
                node.rect.x,
                node.rect.y,
                node.rect.width,
                node.rect.height,
                node.content_rect.x,
                node.content_rect.y,
                node.content_rect.width,
                node.content_rect.height,
                node.data.renderer_tokens,
            );
        }
    });

    // Attempting to use CSS Grid is always rejected loudly:
    let grid_err = parse_tw_extract("grid grid-cols-3 gap-4").unwrap_err();
    println!("CSS Grid rejection verified: {grid_err}");
    Ok(())
}
