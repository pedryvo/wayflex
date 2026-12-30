//! Pure-Flexbox layout and visual style definitions for `wayflex`.

use crate::theme::{Rgba, ThemeTokens};

/// Semantic or literal color reference resolved against [`ThemeTokens`] at paint time.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ColorRef {
    Transparent,
    Surface,
    Panel,
    Card,
    Accent,
    AccentBright,
    Text,
    TextMuted,
    TextOnAccent,
    Border,
    Highlight,
    Exact(Rgba),
    WithAlpha { base: BaseColor, alpha: f32 },
}

/// Base semantic color before alpha modulation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BaseColor {
    Surface,
    Panel,
    Card,
    Accent,
    AccentBright,
    Text,
    TextMuted,
    TextOnAccent,
    Border,
    Highlight,
    White,
    Black,
}

impl ColorRef {
    /// Resolves this color against `tokens`.
    #[must_use]
    pub fn resolve(self, tokens: &ThemeTokens) -> Rgba {
        match self {
            Self::Transparent => Rgba::TRANSPARENT,
            Self::Surface => tokens.surface,
            Self::Panel => tokens.panel,
            Self::Card => tokens.card,
            Self::Accent => tokens.accent,
            Self::AccentBright => tokens.accent_bright,
            Self::Text => tokens.text,
            Self::TextMuted => tokens.text_muted,
            Self::TextOnAccent => tokens.text_on_accent,
            Self::Border => tokens.border,
            Self::Highlight => tokens.highlight,
            Self::Exact(c) => c,
            Self::WithAlpha { base, alpha } => {
                let c = match base {
                    BaseColor::Surface => tokens.surface,
                    BaseColor::Panel => tokens.panel,
                    BaseColor::Card => tokens.card,
                    BaseColor::Accent => tokens.accent,
                    BaseColor::AccentBright => tokens.accent_bright,
                    BaseColor::Text => tokens.text,
                    BaseColor::TextMuted => tokens.text_muted,
                    BaseColor::TextOnAccent => tokens.text_on_accent,
                    BaseColor::Border => tokens.border,
                    BaseColor::Highlight => tokens.highlight,
                    BaseColor::White => Rgba::WHITE,
                    BaseColor::Black => Rgba::BLACK,
                };
                c.with_alpha(alpha)
            }
        }
    }
}

/// Length/percentage/auto dimension for Flexbox sizing, spacing, and insets.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum Dim {
    #[default]
    Auto,
    Px(f32),
    Percent(f32),
}

impl Dim {
    pub(crate) fn to_taffy_dimension(self) -> taffy::Dimension {
        match self {
            Self::Auto => taffy::Dimension::auto(),
            Self::Px(px) => taffy::Dimension::length(px),
            Self::Percent(p) => taffy::Dimension::percent(p),
        }
    }

    pub(crate) fn to_taffy_lpa(self) -> taffy::LengthPercentageAuto {
        match self {
            Self::Auto => taffy::LengthPercentageAuto::auto(),
            Self::Px(px) => taffy::LengthPercentageAuto::length(px),
            Self::Percent(p) => taffy::LengthPercentageAuto::percent(p),
        }
    }

    pub(crate) fn to_taffy_lp(self) -> taffy::LengthPercentage {
        match self {
            Self::Auto => taffy::LengthPercentage::length(0.0),
            Self::Px(px) => taffy::LengthPercentage::length(px),
            Self::Percent(p) => taffy::LengthPercentage::percent(p),
        }
    }
}

/// Four-sided box edges (`top`, `right`, `bottom`, `left`).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Edges<T> {
    pub top: T,
    pub right: T,
    pub bottom: T,
    pub left: T,
}

impl<T: Copy> Edges<T> {
    /// Creates uniform edges with the same value on all four sides.
    #[must_use]
    pub const fn all(v: T) -> Self {
        Self {
            top: v,
            right: v,
            bottom: v,
            left: v,
        }
    }
}

/// Flexbox main-axis direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FlexDirection {
    #[default]
    Row,
    Column,
    RowReverse,
    ColumnReverse,
}

/// Flexbox wrapping behavior.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FlexWrap {
    #[default]
    NoWrap,
    Wrap,
    WrapReverse,
}

/// Main-axis justification.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JustifyContent {
    Start,
    Center,
    End,
    SpaceBetween,
    SpaceAround,
    SpaceEvenly,
}

/// Multi-line cross-axis packing (`align-content` for `flex-wrap` containers).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AlignContent {
    Start,
    Center,
    End,
    Stretch,
    SpaceBetween,
    SpaceAround,
    SpaceEvenly,
}

/// Cross-axis item alignment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AlignItems {
    Start,
    Center,
    End,
    Stretch,
}

/// Self cross-axis override.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AlignSelf {
    Start,
    Center,
    End,
    Stretch,
}

/// Positioning mode (`relative` or `absolute`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PositionMode {
    #[default]
    Relative,
    Absolute,
}

/// Overflow clipping / scroll policy.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum OverflowMode {
    #[default]
    Visible,
    Hidden,
    ScrollY,
}

/// Surface material preset for tactile Aero/Glass/Bevel/Metro rendering.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SurfaceMaterial {
    #[default]
    Solid,
    Glass,
    GlassDark,
    Bevel,
    AeroGradient,
}

/// Elevation shadow preset.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ShadowLevel {
    #[default]
    None,
    Sm,
    Md,
    Lg,
}

/// Horizontal text alignment inside text boxes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TextAlign {
    #[default]
    Left,
    Center,
    Right,
}

/// Complete pure-Flexbox layout and visual style for a single node.
#[derive(Debug, Clone, PartialEq)]
pub struct WayflexStyle {
    // Flexbox layout
    pub hidden: bool,
    pub direction: FlexDirection,
    pub wrap: FlexWrap,
    pub flex_grow: f32,
    pub flex_shrink: f32,
    pub flex_basis: Dim,
    pub justify_content: Option<JustifyContent>,
    pub align_content: Option<AlignContent>,
    pub align_items: Option<AlignItems>,
    pub align_self: Option<AlignSelf>,
    pub gap_x: f32,
    pub gap_y: f32,

    // Box sizing & spacing
    pub width: Dim,
    pub height: Dim,
    pub min_width: Dim,
    pub max_width: Dim,
    pub min_height: Dim,
    pub max_height: Dim,
    pub padding: Edges<f32>,
    pub margin: Edges<Dim>,

    // Position & overflow
    pub position: PositionMode,
    pub inset: Edges<Dim>,
    pub overflow: OverflowMode,

    // Visual appearance
    pub background: Option<ColorRef>,
    pub material: SurfaceMaterial,
    pub border_widths: Edges<f32>,
    pub border_color: Option<ColorRef>,
    pub corner_radius: f32,
    pub shadow: ShadowLevel,
    pub opacity: f32,

    // Typography (inherited from parent containers when `None`, matching CSS/Tailwind)
    pub text_color: Option<ColorRef>,
    pub font_size: Option<f32>,
    pub font_bold: Option<bool>,
    pub font_mono: Option<bool>,
    pub text_align: Option<TextAlign>,
    pub truncate: bool,
}

impl WayflexStyle {
    /// Returns the effective font size in logical pixels (`13.5px` default).
    #[must_use]
    pub fn effective_font_size(&self) -> f32 {
        self.font_size.unwrap_or(13.5)
    }

    /// Returns whether bold font weight is active (`false` default).
    #[must_use]
    pub fn effective_font_bold(&self) -> bool {
        self.font_bold.unwrap_or(false)
    }

    /// Returns whether monospace font family is active (`false` default).
    #[must_use]
    pub fn effective_font_mono(&self) -> bool {
        self.font_mono.unwrap_or(false)
    }

    /// Returns the effective horizontal text alignment (`TextAlign::Left` default).
    #[must_use]
    pub fn effective_text_align(&self) -> TextAlign {
        self.text_align.unwrap_or(TextAlign::Left)
    }

    /// Inherits unset typography properties from `parent`, matching CSS/Tailwind cascades.
    pub fn inherit_typography_from(&mut self, parent: &Self) {
        if self.text_color.is_none() {
            self.text_color = parent.text_color;
        }
        if self.font_size.is_none() {
            self.font_size = parent.font_size;
        }
        if self.font_bold.is_none() {
            self.font_bold = parent.font_bold;
        }
        if self.font_mono.is_none() {
            self.font_mono = parent.font_mono;
        }
        if self.text_align.is_none() {
            self.text_align = parent.text_align;
        }
    }
}

impl Default for WayflexStyle {
    fn default() -> Self {
        Self {
            hidden: false,
            direction: FlexDirection::Row,
            wrap: FlexWrap::NoWrap,
            flex_grow: 0.0,
            flex_shrink: 1.0,
            flex_basis: Dim::Auto,
            justify_content: None,
            align_content: None,
            align_items: None,
            align_self: None,
            gap_x: 0.0,
            gap_y: 0.0,
            width: Dim::Auto,
            height: Dim::Auto,
            min_width: Dim::Auto,
            max_width: Dim::Auto,
            min_height: Dim::Auto,
            max_height: Dim::Auto,
            padding: Edges::all(0.0),
            margin: Edges::all(Dim::Px(0.0)),
            position: PositionMode::Relative,
            inset: Edges::all(Dim::Auto),
            overflow: OverflowMode::Visible,
            background: None,
            material: SurfaceMaterial::Solid,
            border_widths: Edges::all(0.0),
            border_color: None,
            corner_radius: 0.0,
            shadow: ShadowLevel::None,
            opacity: 1.0,
            text_color: None,
            font_size: None,
            font_bold: None,
            font_mono: None,
            text_align: None,
            truncate: false,
        }
    }
}

/// Optional visual overrides applied when a node is hovered, active/pressed, or selected.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct StateVisualPatch {
    pub background: Option<ColorRef>,
    pub material: Option<SurfaceMaterial>,
    pub border_color: Option<ColorRef>,
    pub border_width: Option<f32>,
    pub text_color: Option<ColorRef>,
    pub opacity: Option<f32>,
    pub shadow: Option<ShadowLevel>,
}

impl StateVisualPatch {
    /// Applies non-`None` overrides onto `target`.
    pub fn apply_to(&self, target: &mut WayflexStyle) {
        if let Some(bg) = self.background {
            target.background = Some(bg);
        }
        if let Some(mat) = self.material {
            target.material = mat;
        }
        if let Some(bc) = self.border_color {
            target.border_color = Some(bc);
        }
        if let Some(bw) = self.border_width {
            target.border_widths = Edges::all(bw);
        }
        if let Some(tc) = self.text_color {
            target.text_color = Some(tc);
        }
        if let Some(op) = self.opacity {
            target.opacity = op;
        }
        if let Some(sh) = self.shadow {
            target.shadow = sh;
        }
    }
}

/// Complete style bundle for a node: base style + interactive state overlays.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct StyleSet {
    pub base: WayflexStyle,
    pub hover: StateVisualPatch,
    pub active: StateVisualPatch,
    pub selected: StateVisualPatch,
}

/// Interactive state flags evaluated during rendering.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct NodeInteraction {
    pub hovered: bool,
    pub pressed: bool,
    pub selected: bool,
}

impl StyleSet {
    /// Resolves the effective [`WayflexStyle`] for the given interactive state.
    #[must_use]
    pub fn resolve(&self, interaction: NodeInteraction) -> WayflexStyle {
        let mut out = self.base.clone();
        if interaction.selected {
            self.selected.apply_to(&mut out);
        }
        if interaction.hovered {
            self.hover.apply_to(&mut out);
        }
        if interaction.pressed {
            self.active.apply_to(&mut out);
        }
        out
    }
}

impl WayflexStyle {
    /// Converts this pure-Flexbox style into a [`taffy::Style`].
    #[must_use]
    pub fn to_taffy(&self) -> taffy::Style {
        use taffy::prelude as tp;

        let display = if self.hidden {
            tp::Display::None
        } else {
            tp::Display::Flex
        };

        let flex_direction = match self.direction {
            FlexDirection::Row => tp::FlexDirection::Row,
            FlexDirection::Column => tp::FlexDirection::Column,
            FlexDirection::RowReverse => tp::FlexDirection::RowReverse,
            FlexDirection::ColumnReverse => tp::FlexDirection::ColumnReverse,
        };

        let flex_wrap = match self.wrap {
            FlexWrap::NoWrap => tp::FlexWrap::NoWrap,
            FlexWrap::Wrap => tp::FlexWrap::Wrap,
            FlexWrap::WrapReverse => tp::FlexWrap::WrapReverse,
        };

        let justify_content = self
            .justify_content
            .map(|j| match j {
                JustifyContent::Start => taffy::JustifyContent::FLEX_START,
                JustifyContent::Center => taffy::JustifyContent::CENTER,
                JustifyContent::End => taffy::JustifyContent::FLEX_END,
                JustifyContent::SpaceBetween => taffy::JustifyContent::SPACE_BETWEEN,
                JustifyContent::SpaceAround => taffy::JustifyContent::SPACE_AROUND,
                JustifyContent::SpaceEvenly => taffy::JustifyContent::SPACE_EVENLY,
            })
            .unwrap_or(taffy::JustifyContent::NORMAL);

        let align_content = self
            .align_content
            .map(|ac| match ac {
                AlignContent::Start => taffy::AlignContent::FLEX_START,
                AlignContent::Center => taffy::AlignContent::CENTER,
                AlignContent::End => taffy::AlignContent::FLEX_END,
                AlignContent::Stretch => taffy::AlignContent::STRETCH,
                AlignContent::SpaceBetween => taffy::AlignContent::SPACE_BETWEEN,
                AlignContent::SpaceAround => taffy::AlignContent::SPACE_AROUND,
                AlignContent::SpaceEvenly => taffy::AlignContent::SPACE_EVENLY,
            })
            .unwrap_or(taffy::AlignContent::NORMAL);

        let align_items = self
            .align_items
            .map(|a| match a {
                AlignItems::Start => taffy::AlignItems::FLEX_START,
                AlignItems::Center => taffy::AlignItems::CENTER,
                AlignItems::End => taffy::AlignItems::FLEX_END,
                AlignItems::Stretch => taffy::AlignItems::STRETCH,
            })
            .unwrap_or(taffy::AlignItems::NORMAL);

        let align_self = self.align_self.map(|a| match a {
            AlignSelf::Start => taffy::AlignSelf::FLEX_START,
            AlignSelf::Center => taffy::AlignSelf::CENTER,
            AlignSelf::End => taffy::AlignSelf::FLEX_END,
            AlignSelf::Stretch => taffy::AlignSelf::STRETCH,
        });

        let position = match self.position {
            PositionMode::Relative => tp::Position::Relative,
            PositionMode::Absolute => tp::Position::Absolute,
        };

        let (overflow_x, overflow_y) = match self.overflow {
            OverflowMode::Visible => (taffy::Overflow::Visible, taffy::Overflow::Visible),
            OverflowMode::Hidden => (taffy::Overflow::Hidden, taffy::Overflow::Hidden),
            OverflowMode::ScrollY => (taffy::Overflow::Hidden, taffy::Overflow::Scroll),
        };

        taffy::Style {
            display,
            overflow: taffy::Point {
                x: overflow_x,
                y: overflow_y,
            },
            position,
            inset: tp::Rect {
                left: self.inset.left.to_taffy_lpa(),
                right: self.inset.right.to_taffy_lpa(),
                top: self.inset.top.to_taffy_lpa(),
                bottom: self.inset.bottom.to_taffy_lpa(),
            },
            size: tp::Size {
                width: self.width.to_taffy_dimension(),
                height: self.height.to_taffy_dimension(),
            },
            min_size: tp::Size {
                width: self.min_width.to_taffy_lpa(),
                height: self.min_height.to_taffy_lpa(),
            },
            max_size: tp::Size {
                width: self.max_width.to_taffy_lpa(),
                height: self.max_height.to_taffy_lpa(),
            },
            margin: tp::Rect {
                left: self.margin.left.to_taffy_lpa(),
                right: self.margin.right.to_taffy_lpa(),
                top: self.margin.top.to_taffy_lpa(),
                bottom: self.margin.bottom.to_taffy_lpa(),
            },
            padding: tp::Rect {
                left: Dim::Px(self.padding.left).to_taffy_lp(),
                right: Dim::Px(self.padding.right).to_taffy_lp(),
                top: Dim::Px(self.padding.top).to_taffy_lp(),
                bottom: Dim::Px(self.padding.bottom).to_taffy_lp(),
            },
            border: tp::Rect {
                left: Dim::Px(self.border_widths.left).to_taffy_lp(),
                right: Dim::Px(self.border_widths.right).to_taffy_lp(),
                top: Dim::Px(self.border_widths.top).to_taffy_lp(),
                bottom: Dim::Px(self.border_widths.bottom).to_taffy_lp(),
            },
            flex_direction,
            flex_wrap,
            flex_grow: self.flex_grow,
            flex_shrink: self.flex_shrink,
            flex_basis: self.flex_basis.to_taffy_dimension(),
            justify_content,
            align_content,
            align_items,
            align_self,
            gap: tp::Size {
                width: Dim::Px(self.gap_x).to_taffy_lp(),
                height: Dim::Px(self.gap_y).to_taffy_lp(),
            },
            ..taffy::Style::DEFAULT
        }
    }
}
