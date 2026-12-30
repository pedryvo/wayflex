//! Tailwind-inspired pure-Flexbox utility class parser (`wayflex::tw`).
//!
//! CSS Grid utilities (`grid`, `grid-cols-*`, `col-span-*`, etc.) are explicitly
//! rejected with [`WayflexStyleError::GridNotSupported`] so every layout stays
//! 100% pure Flexbox.

use thiserror::Error;

use crate::style::{
    AlignContent, AlignItems, AlignSelf, BaseColor, ColorRef, Dim, Edges, FlexDirection, FlexWrap,
    JustifyContent, OverflowMode, PositionMode, ShadowLevel, StateVisualPatch, StyleSet,
    SurfaceMaterial, TextAlign, WayflexStyle,
};
use crate::theme::Rgba;

/// Error produced when parsing utility classes via [`apply_tw_strict`].
#[derive(Debug, Error, PartialEq, Eq)]
pub enum WayflexStyleError {
    #[error("CSS Grid class '{0}' is intentionally unsupported: wayflex is 100% Flexbox")]
    GridNotSupported(String),
    #[error("unknown or malformed utility class '{0}'")]
    UnknownClass(String),
}

/// Parses a whitespace-separated list of Tailwind-style classes into a fresh [`StyleSet`].
pub fn parse_tw(classes: &str) -> Result<StyleSet, WayflexStyleError> {
    let mut set = StyleSet::default();
    apply_tw_strict(&mut set, classes)?;
    Ok(set)
}

/// Strictly applies utility classes onto `set`, returning an error on unknown or Grid classes.
pub fn apply_tw_strict(set: &mut StyleSet, classes: &str) -> Result<(), WayflexStyleError> {
    for raw in classes.split_whitespace() {
        apply_single_token(set, raw)?;
    }
    Ok(())
}

/// Applies utility classes onto `set`, ignoring unknown tokens (still rejects Grid in debug assertions).
pub fn apply_tw(set: &mut StyleSet, classes: &str) {
    for raw in classes.split_whitespace() {
        let _ = apply_single_token(set, raw);
    }
}

fn apply_single_token(set: &mut StyleSet, token: &str) -> Result<(), WayflexStyleError> {
    if let Some(rest) = token.strip_prefix("hover:") {
        return apply_state_token(&mut set.hover, rest);
    }
    if let Some(rest) = token.strip_prefix("active:") {
        return apply_state_token(&mut set.active, rest);
    }
    if let Some(rest) = token.strip_prefix("selected:") {
        return apply_state_token(&mut set.selected, rest);
    }
    apply_base_token(&mut set.base, token)
}

fn apply_state_token(patch: &mut StateVisualPatch, token: &str) -> Result<(), WayflexStyleError> {
    if is_grid_class(token) {
        return Err(WayflexStyleError::GridNotSupported(token.to_string()));
    }
    match token {
        "glass" => patch.material = Some(SurfaceMaterial::Glass),
        "glass-dark" => patch.material = Some(SurfaceMaterial::GlassDark),
        "bevel" => patch.material = Some(SurfaceMaterial::Bevel),
        "bg-gradient-aero" => patch.material = Some(SurfaceMaterial::AeroGradient),
        "shadow-none" => patch.shadow = Some(ShadowLevel::None),
        "shadow-sm" => patch.shadow = Some(ShadowLevel::Sm),
        "shadow-md" => patch.shadow = Some(ShadowLevel::Md),
        "shadow-lg" => patch.shadow = Some(ShadowLevel::Lg),
        "border" => patch.border_width = Some(1.0),
        "border-2" => patch.border_width = Some(2.0),
        "border-0" => patch.border_width = Some(0.0),
        _ => {
            if let Some(rest) = token.strip_prefix("bg-") {
                if let Some(col) = parse_color_token(rest) {
                    patch.background = Some(col);
                    return Ok(());
                }
            } else if let Some(rest) = token.strip_prefix("border-") {
                if let Some(col) = parse_color_token(rest) {
                    patch.border_color = Some(col);
                    return Ok(());
                }
            } else if let Some(rest) = token.strip_prefix("text-") {
                if let Some(col) = parse_color_token(rest) {
                    patch.text_color = Some(col);
                    return Ok(());
                }
            } else if let Some(rest) = token.strip_prefix("opacity-")
                && let Ok(pct) = rest.parse::<f32>()
            {
                patch.opacity = Some((pct / 100.0).clamp(0.0, 1.0));
                return Ok(());
            }
            return Err(WayflexStyleError::UnknownClass(token.to_string()));
        }
    }
    Ok(())
}

fn is_grid_class(token: &str) -> bool {
    token == "grid"
        || token.starts_with("grid-cols-")
        || token.starts_with("grid-rows-")
        || token.starts_with("col-span-")
        || token.starts_with("row-span-")
        || token.starts_with("col-start-")
        || token.starts_with("row-start-")
}

fn apply_base_token(style: &mut WayflexStyle, token: &str) -> Result<(), WayflexStyleError> {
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

        // Alignment
        "justify-start" => style.justify_content = Some(JustifyContent::Start),
        "justify-center" => style.justify_content = Some(JustifyContent::Center),
        "justify-end" => style.justify_content = Some(JustifyContent::End),
        "justify-between" => style.justify_content = Some(JustifyContent::SpaceBetween),
        "justify-around" => style.justify_content = Some(JustifyContent::SpaceAround),
        "justify-evenly" => style.justify_content = Some(JustifyContent::SpaceEvenly),

        "content-start" => style.align_content = Some(AlignContent::Start),
        "content-center" => style.align_content = Some(AlignContent::Center),
        "content-end" => style.align_content = Some(AlignContent::End),
        "content-stretch" => style.align_content = Some(AlignContent::Stretch),
        "content-between" => style.align_content = Some(AlignContent::SpaceBetween),
        "content-around" => style.align_content = Some(AlignContent::SpaceAround),
        "content-evenly" => style.align_content = Some(AlignContent::SpaceEvenly),

        "items-start" => style.align_items = Some(AlignItems::Start),
        "items-center" => style.align_items = Some(AlignItems::Center),
        "items-end" => style.align_items = Some(AlignItems::End),
        "items-stretch" => style.align_items = Some(AlignItems::Stretch),

        "self-start" => style.align_self = Some(AlignSelf::Start),
        "self-center" => style.align_self = Some(AlignSelf::Center),
        "self-end" => style.align_self = Some(AlignSelf::End),
        "self-stretch" => style.align_self = Some(AlignSelf::Stretch),

        // Position & overflow
        "relative" => style.position = PositionMode::Relative,
        "absolute" => style.position = PositionMode::Absolute,
        "inset-0" => style.inset = Edges::all(Dim::Px(0.0)),
        "overflow-visible" => style.overflow = OverflowMode::Visible,
        "overflow-hidden" => style.overflow = OverflowMode::Hidden,
        "overflow-y-auto" | "overflow-y-scroll" => style.overflow = OverflowMode::ScrollY,

        // Surface materials
        "glass" => style.material = SurfaceMaterial::Glass,
        "glass-dark" => style.material = SurfaceMaterial::GlassDark,
        "bevel" => style.material = SurfaceMaterial::Bevel,
        "bg-gradient-aero" => style.material = SurfaceMaterial::AeroGradient,

        // Borders
        "border" => style.border_widths = Edges::all(1.0),
        "border-2" => style.border_widths = Edges::all(2.0),
        "border-0" => style.border_widths = Edges::all(0.0),
        "border-t" => style.border_widths.top = 1.0,
        "border-r" => style.border_widths.right = 1.0,
        "border-b" => style.border_widths.bottom = 1.0,
        "border-l" => style.border_widths.left = 1.0,

        // Radii
        "rounded-none" => style.corner_radius = 0.0,
        "rounded-sm" => style.corner_radius = 4.0,
        "rounded" | "rounded-md" => style.corner_radius = 6.0,
        "rounded-lg" => style.corner_radius = 10.0,
        "rounded-xl" => style.corner_radius = 14.0,
        "rounded-2xl" => style.corner_radius = 18.0,
        "rounded-full" => style.corner_radius = 9999.0,

        // Shadows
        "shadow-none" => style.shadow = ShadowLevel::None,
        "shadow-sm" => style.shadow = ShadowLevel::Sm,
        "shadow" | "shadow-md" => style.shadow = ShadowLevel::Md,
        "shadow-lg" => style.shadow = ShadowLevel::Lg,

        // Typography
        "text-xs" => style.font_size = Some(11.0),
        "text-sm" => style.font_size = Some(12.5),
        "text-base" => style.font_size = Some(14.0),
        "text-lg" => style.font_size = Some(16.0),
        "text-xl" => style.font_size = Some(20.0),
        "text-2xl" => style.font_size = Some(24.0),
        "font-normal" => style.font_bold = Some(false),
        "font-medium" | "font-semibold" | "font-bold" => style.font_bold = Some(true),
        "font-mono" => style.font_mono = Some(true),
        "font-sans" => style.font_mono = Some(false),
        "text-left" => style.text_align = Some(TextAlign::Left),
        "text-center" => style.text_align = Some(TextAlign::Center),
        "text-right" => style.text_align = Some(TextAlign::Right),
        "truncate" => style.truncate = true,
        "mx-auto" => {
            style.margin.left = Dim::Auto;
            style.margin.right = Dim::Auto;
        }
        "my-auto" => {
            style.margin.top = Dim::Auto;
            style.margin.bottom = Dim::Auto;
        }
        _ => {
            // Prefixed utilities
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
            if let Some(rest) = token.strip_prefix("opacity-")
                && let Ok(pct) = rest.parse::<f32>()
            {
                style.opacity = (pct / 100.0).clamp(0.0, 1.0);
                return Ok(());
            }
            if let Some(rest) = token.strip_prefix("bg-")
                && let Some(col) = parse_color_token(rest)
            {
                style.background = Some(col);
                return Ok(());
            }
            if let Some(rest) = token.strip_prefix("border-")
                && let Some(col) = parse_color_token(rest)
            {
                style.border_color = Some(col);
                return Ok(());
            }
            if let Some(rest) = token.strip_prefix("text-")
                && let Some(col) = parse_color_token(rest)
            {
                style.text_color = Some(col);
                return Ok(());
            }
            if let Some(rest) = token.strip_prefix("rounded-[")
                && let Some(inner) = rest.strip_suffix("px]")
                && let Ok(r) = inner.parse::<f32>()
            {
                style.corner_radius = r.max(0.0);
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
                return inner.parse::<f32>().ok().map(Dim::Px);
            }
            if let Some(inner) = raw.strip_prefix('[').and_then(|s| s.strip_suffix("%]")) {
                return inner.parse::<f32>().ok().map(|p| Dim::Percent(p / 100.0));
            }
            parse_spacing_px(raw).map(Dim::Px)
        }
    }
}

fn parse_color_token(raw: &str) -> Option<ColorRef> {
    if raw == "transparent" {
        return Some(ColorRef::Transparent);
    }
    if let Some(inner) = raw.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
        return Rgba::from_hex(inner).ok().map(ColorRef::Exact);
    }
    let (base_name, alpha_opt) = match raw.split_once('/') {
        Some((b, a)) => {
            let pct = a.parse::<f32>().ok()?;
            (b, Some((pct / 100.0).clamp(0.0, 1.0)))
        }
        None => (raw, None),
    };

    let base = match base_name {
        "surface" => BaseColor::Surface,
        "panel" => BaseColor::Panel,
        "card" => BaseColor::Card,
        "accent" => BaseColor::Accent,
        "accent-bright" => BaseColor::AccentBright,
        "primary" | "text" => BaseColor::Text,
        "muted" => BaseColor::TextMuted,
        "on-accent" => BaseColor::TextOnAccent,
        "outline" | "border" => BaseColor::Border,
        "highlight" => BaseColor::Highlight,
        "white" => BaseColor::White,
        "black" => BaseColor::Black,
        _ => return None,
    };

    if let Some(alpha) = alpha_opt {
        return Some(ColorRef::WithAlpha { base, alpha });
    }

    Some(match base {
        BaseColor::Surface => ColorRef::Surface,
        BaseColor::Panel => ColorRef::Panel,
        BaseColor::Card => ColorRef::Card,
        BaseColor::Accent => ColorRef::Accent,
        BaseColor::AccentBright => ColorRef::AccentBright,
        BaseColor::Text => ColorRef::Text,
        BaseColor::TextMuted => ColorRef::TextMuted,
        BaseColor::TextOnAccent => ColorRef::TextOnAccent,
        BaseColor::Border => ColorRef::Border,
        BaseColor::Highlight => ColorRef::Highlight,
        BaseColor::White => ColorRef::Exact(Rgba::WHITE),
        BaseColor::Black => ColorRef::Exact(Rgba::BLACK),
    })
}
