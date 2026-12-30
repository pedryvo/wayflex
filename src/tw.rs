//! Tailwind-inspired pure-Flexbox utility parser (`wayflex::tw`).
//!
//! CSS Grid classes (`grid`, `grid-cols-*`, `col-span-*`, etc.) are explicitly
//! rejected with [`WayflexStyleError::GridNotSupported`] so every layout stays
//! 100% pure Flexbox.
//!
//! Applications that maintain their own visual/theme utilities (e.g. colors,
//! glass effects, shadows) can use [`parse_tw_extract`] to parse all Flexbox
//! layout tokens while collecting any custom visual tokens in order.

use thiserror::Error;

use crate::style::{
    AlignContent, AlignItems, AlignSelf, Dim, Edges, FlexDirection, FlexStyle, FlexWrap,
    JustifyContent, OverflowMode, PositionMode,
};

/// Error produced when parsing utility classes via [`parse_tw`], [`apply_tw_strict`], or [`parse_tw_extract`].
#[derive(Debug, Error, PartialEq, Eq)]
pub enum WayflexStyleError {
    #[error("CSS Grid class '{0}' is intentionally unsupported: wayflex is 100% Flexbox")]
    GridNotSupported(String),
    #[error("unknown or malformed Flexbox layout class '{0}'")]
    UnknownClass(String),
}

/// Strictly parses whitespace-separated Tailwind Flexbox classes into a fresh [`FlexStyle`].
///
/// Rejects CSS Grid classes with [`WayflexStyleError::GridNotSupported`] and unknown classes
/// with [`WayflexStyleError::UnknownClass`].
pub fn parse_tw(classes: &str) -> Result<FlexStyle, WayflexStyleError> {
    let mut style = FlexStyle::default();
    apply_tw_strict(&mut style, classes)?;
    Ok(style)
}

/// Strictly applies Tailwind Flexbox utility classes onto `style`.
pub fn apply_tw_strict(style: &mut FlexStyle, classes: &str) -> Result<(), WayflexStyleError> {
    for raw in classes.split_whitespace() {
        apply_token(style, raw)?;
    }
    Ok(())
}

/// Applies all recognized Flexbox utility classes onto `style`, ignoring non-layout tokens.
///
/// Note: in debug builds, CSS Grid tokens trigger a `debug_assert!`. For explicit error
/// handling on Grid or unknown classes, prefer [`apply_tw_strict`] or [`parse_tw_extract`].
pub fn apply_tw(style: &mut FlexStyle, classes: &str) {
    for raw in classes.split_whitespace() {
        debug_assert!(
            !is_grid_class(raw),
            "wayflex is 100% Flexbox: CSS Grid class '{raw}' is not supported"
        );
        let _ = apply_token(style, raw);
    }
}

/// Parses all Flexbox layout utilities into a [`FlexStyle`] while returning any unrecognized
/// non-Grid tokens (such as your renderer's own color, theme, or surface utilities).
///
/// CSS Grid classes are still strictly rejected with [`WayflexStyleError::GridNotSupported`].
pub fn parse_tw_extract(classes: &str) -> Result<(FlexStyle, Vec<&str>), WayflexStyleError> {
    let mut style = FlexStyle::default();
    let mut extras = Vec::new();
    for raw in classes.split_whitespace() {
        match apply_token(&mut style, raw) {
            Ok(()) => {}
            Err(WayflexStyleError::GridNotSupported(tok)) => {
                return Err(WayflexStyleError::GridNotSupported(tok));
            }
            Err(WayflexStyleError::UnknownClass(_)) => extras.push(raw),
        }
    }
    Ok((style, extras))
}

/// Returns `true` if `token` is a Tailwind CSS Grid utility class.
#[must_use]
pub fn is_grid_class(token: &str) -> bool {
    token == "grid"
        || token == "inline-grid"
        || token.starts_with("grid-cols-")
        || token.starts_with("grid-rows-")
        || token.starts_with("grid-flow-")
        || token.starts_with("col-span-")
        || token.starts_with("row-span-")
        || token.starts_with("col-start-")
        || token.starts_with("row-start-")
        || token.starts_with("col-end-")
        || token.starts_with("row-end-")
        || token.starts_with("auto-cols-")
        || token.starts_with("auto-rows-")
}

fn apply_token(style: &mut FlexStyle, token: &str) -> Result<(), WayflexStyleError> {
    if is_grid_class(token) {
        return Err(WayflexStyleError::GridNotSupported(token.to_string()));
    }

    match token {
        // Display & Flexbox direction/wrap
        "flex" => style.hidden = false,
        "hidden" => style.hidden = true,
        "flex-row" => style.direction = FlexDirection::Row,
        "flex-col" => style.direction = FlexDirection::Column,
        "flex-row-reverse" => style.direction = FlexDirection::RowReverse,
        "flex-col-reverse" => style.direction = FlexDirection::ColumnReverse,
        "flex-wrap" => style.wrap = FlexWrap::Wrap,
        "flex-nowrap" => style.wrap = FlexWrap::NoWrap,
        "flex-wrap-reverse" => style.wrap = FlexWrap::WrapReverse,

        // Flex grow/shrink/basis shorthands
        "flex-1" => {
            style.flex_grow = 1.0;
            style.flex_shrink = 1.0;
            style.flex_basis = Dim::Px(0.0);
        }
        "flex-auto" => {
            style.flex_grow = 1.0;
            style.flex_shrink = 1.0;
            style.flex_basis = Dim::Auto;
        }
        "flex-initial" => {
            style.flex_grow = 0.0;
            style.flex_shrink = 1.0;
            style.flex_basis = Dim::Auto;
        }
        "flex-none" => {
            style.flex_grow = 0.0;
            style.flex_shrink = 0.0;
            style.flex_basis = Dim::Auto;
        }
        "grow" => style.flex_grow = 1.0,
        "grow-0" => style.flex_grow = 0.0,
        "shrink" => style.flex_shrink = 1.0,
        "shrink-0" => style.flex_shrink = 0.0,

        // Main-axis justification
        "justify-start" => style.justify_content = Some(JustifyContent::Start),
        "justify-center" => style.justify_content = Some(JustifyContent::Center),
        "justify-end" => style.justify_content = Some(JustifyContent::End),
        "justify-between" => style.justify_content = Some(JustifyContent::SpaceBetween),
        "justify-around" => style.justify_content = Some(JustifyContent::SpaceAround),
        "justify-evenly" => style.justify_content = Some(JustifyContent::SpaceEvenly),

        // Multi-line cross-axis distribution
        "content-start" => style.align_content = Some(AlignContent::Start),
        "content-center" => style.align_content = Some(AlignContent::Center),
        "content-end" => style.align_content = Some(AlignContent::End),
        "content-stretch" => style.align_content = Some(AlignContent::Stretch),
        "content-between" => style.align_content = Some(AlignContent::SpaceBetween),
        "content-around" => style.align_content = Some(AlignContent::SpaceAround),
        "content-evenly" => style.align_content = Some(AlignContent::SpaceEvenly),

        // Cross-axis alignment
        "items-start" => style.align_items = Some(AlignItems::Start),
        "items-center" => style.align_items = Some(AlignItems::Center),
        "items-end" => style.align_items = Some(AlignItems::End),
        "items-stretch" => style.align_items = Some(AlignItems::Stretch),

        "self-start" => style.align_self = Some(AlignSelf::Start),
        "self-center" => style.align_self = Some(AlignSelf::Center),
        "self-end" => style.align_self = Some(AlignSelf::End),
        "self-stretch" => style.align_self = Some(AlignSelf::Stretch),

        // Positioning & overflow
        "relative" => style.position = PositionMode::Relative,
        "absolute" => style.position = PositionMode::Absolute,
        "inset-0" => style.inset = Edges::all(Dim::Px(0.0)),
        "overflow-visible" => style.overflow = OverflowMode::Visible,
        "overflow-hidden" => style.overflow = OverflowMode::Hidden,
        "overflow-y-auto" | "overflow-y-scroll" => style.overflow = OverflowMode::ScrollY,

        // Box-model border thicknesses
        "border" => style.border = Edges::all(1.0),
        "border-0" => style.border = Edges::all(0.0),
        "border-2" => style.border = Edges::all(2.0),
        "border-4" => style.border = Edges::all(4.0),
        "border-t" => style.border.top = 1.0,
        "border-r" => style.border.right = 1.0,
        "border-b" => style.border.bottom = 1.0,
        "border-l" => style.border.left = 1.0,

        // Aspect ratios
        "aspect-auto" => style.aspect_ratio = None,
        "aspect-square" => style.aspect_ratio = Some(1.0),
        "aspect-video" => style.aspect_ratio = Some(16.0 / 9.0),

        // Centered margins
        "mx-auto" => {
            style.margin.left = Dim::Auto;
            style.margin.right = Dim::Auto;
        }
        "my-auto" => {
            style.margin.top = Dim::Auto;
            style.margin.bottom = Dim::Auto;
        }

        _ => {
            if let Some(rest) = token.strip_prefix("gap-x-")
                && let Some(px) = parse_spacing_px(rest)
            {
                style.gap_x = px;
                return Ok(());
            }
            if let Some(rest) = token.strip_prefix("gap-y-")
                && let Some(px) = parse_spacing_px(rest)
            {
                style.gap_y = px;
                return Ok(());
            }
            if let Some(rest) = token.strip_prefix("gap-")
                && let Some(px) = parse_spacing_px(rest)
            {
                style.gap_x = px;
                style.gap_y = px;
                return Ok(());
            }
            if let Some(rest) = token.strip_prefix("basis-")
                && let Some(dim) = parse_dim(rest)
            {
                style.flex_basis = dim;
                return Ok(());
            }
            if let Some(rest) = token.strip_prefix("min-w-")
                && let Some(dim) = parse_dim(rest)
            {
                style.min_width = dim;
                return Ok(());
            }
            if let Some(rest) = token.strip_prefix("max-w-")
                && let Some(dim) = parse_dim(rest)
            {
                style.max_width = dim;
                return Ok(());
            }
            if let Some(rest) = token.strip_prefix("min-h-")
                && let Some(dim) = parse_dim(rest)
            {
                style.min_height = dim;
                return Ok(());
            }
            if let Some(rest) = token.strip_prefix("max-h-")
                && let Some(dim) = parse_dim(rest)
            {
                style.max_height = dim;
                return Ok(());
            }
            if let Some(rest) = token.strip_prefix("w-")
                && let Some(dim) = parse_dim(rest)
            {
                style.width = dim;
                return Ok(());
            }
            if let Some(rest) = token.strip_prefix("h-")
                && let Some(dim) = parse_dim(rest)
            {
                style.height = dim;
                return Ok(());
            }
            if let Some(rest) = token.strip_prefix("px-")
                && let Some(px) = parse_spacing_px(rest)
            {
                style.padding.left = px;
                style.padding.right = px;
                return Ok(());
            }
            if let Some(rest) = token.strip_prefix("py-")
                && let Some(px) = parse_spacing_px(rest)
            {
                style.padding.top = px;
                style.padding.bottom = px;
                return Ok(());
            }
            if let Some(rest) = token.strip_prefix("pt-")
                && let Some(px) = parse_spacing_px(rest)
            {
                style.padding.top = px;
                return Ok(());
            }
            if let Some(rest) = token.strip_prefix("pr-")
                && let Some(px) = parse_spacing_px(rest)
            {
                style.padding.right = px;
                return Ok(());
            }
            if let Some(rest) = token.strip_prefix("pb-")
                && let Some(px) = parse_spacing_px(rest)
            {
                style.padding.bottom = px;
                return Ok(());
            }
            if let Some(rest) = token.strip_prefix("pl-")
                && let Some(px) = parse_spacing_px(rest)
            {
                style.padding.left = px;
                return Ok(());
            }
            if let Some(rest) = token.strip_prefix("p-")
                && let Some(px) = parse_spacing_px(rest)
            {
                style.padding = Edges::all(px);
                return Ok(());
            }
            if let Some(rest) = token.strip_prefix("mx-")
                && let Some(dim) = parse_dim(rest)
            {
                style.margin.left = dim;
                style.margin.right = dim;
                return Ok(());
            }
            if let Some(rest) = token.strip_prefix("my-")
                && let Some(dim) = parse_dim(rest)
            {
                style.margin.top = dim;
                style.margin.bottom = dim;
                return Ok(());
            }
            if let Some(rest) = token.strip_prefix("mt-")
                && let Some(dim) = parse_dim(rest)
            {
                style.margin.top = dim;
                return Ok(());
            }
            if let Some(rest) = token.strip_prefix("mr-")
                && let Some(dim) = parse_dim(rest)
            {
                style.margin.right = dim;
                return Ok(());
            }
            if let Some(rest) = token.strip_prefix("mb-")
                && let Some(dim) = parse_dim(rest)
            {
                style.margin.bottom = dim;
                return Ok(());
            }
            if let Some(rest) = token.strip_prefix("ml-")
                && let Some(dim) = parse_dim(rest)
            {
                style.margin.left = dim;
                return Ok(());
            }
            if let Some(rest) = token.strip_prefix("m-")
                && let Some(dim) = parse_dim(rest)
            {
                style.margin = Edges::all(dim);
                return Ok(());
            }
            if let Some(rest) = token.strip_prefix("inset-")
                && let Some(dim) = parse_dim(rest)
            {
                style.inset = Edges::all(dim);
                return Ok(());
            }
            if let Some(rest) = token.strip_prefix("top-")
                && let Some(dim) = parse_dim(rest)
            {
                style.inset.top = dim;
                return Ok(());
            }
            if let Some(rest) = token.strip_prefix("right-")
                && let Some(dim) = parse_dim(rest)
            {
                style.inset.right = dim;
                return Ok(());
            }
            if let Some(rest) = token.strip_prefix("bottom-")
                && let Some(dim) = parse_dim(rest)
            {
                style.inset.bottom = dim;
                return Ok(());
            }
            if let Some(rest) = token.strip_prefix("left-")
                && let Some(dim) = parse_dim(rest)
            {
                style.inset.left = dim;
                return Ok(());
            }
            if let Some(rest) = token.strip_prefix("border-[")
                && let Some(inner) = rest.strip_suffix("px]")
                && let Ok(px) = inner.parse::<f32>()
                && px.is_finite()
                && px >= 0.0
            {
                style.border = Edges::all(px);
                return Ok(());
            }
            return Err(WayflexStyleError::UnknownClass(token.to_string()));
        }
    }

    Ok(())
}

fn parse_spacing_px(raw: &str) -> Option<f32> {
    if let Some(inner) = raw.strip_prefix('[').and_then(|s| s.strip_suffix("px]")) {
        return inner.parse::<f32>().ok().filter(|v| v.is_finite());
    }
    if raw == "px" {
        return Some(1.0);
    }
    let units: f32 = raw.parse().ok()?;
    if units.is_finite() {
        Some(units * 4.0)
    } else {
        None
    }
}

fn parse_dim(raw: &str) -> Option<Dim> {
    match raw {
        "auto" => Some(Dim::Auto),
        "full" => Some(Dim::Percent(1.0)),
        "1/2" => Some(Dim::Percent(0.5)),
        "1/3" => Some(Dim::Percent(1.0 / 3.0)),
        "2/3" => Some(Dim::Percent(2.0 / 3.0)),
        "1/4" => Some(Dim::Percent(0.25)),
        "3/4" => Some(Dim::Percent(0.75)),
        "1/5" => Some(Dim::Percent(0.20)),
        "2/5" => Some(Dim::Percent(0.40)),
        "3/5" => Some(Dim::Percent(0.60)),
        "4/5" => Some(Dim::Percent(0.80)),
        _ => {
            if let Some(inner) = raw.strip_prefix('[').and_then(|s| s.strip_suffix("px]")) {
                return inner
                    .parse::<f32>()
                    .ok()
                    .filter(|v| v.is_finite())
                    .map(Dim::Px);
            }
            if let Some(inner) = raw.strip_prefix('[').and_then(|s| s.strip_suffix("%]")) {
                return inner
                    .parse::<f32>()
                    .ok()
                    .filter(|v| v.is_finite())
                    .map(|p| Dim::Percent(p / 100.0));
            }
            parse_spacing_px(raw).map(Dim::Px)
        }
    }
}
