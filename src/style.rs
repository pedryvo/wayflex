//! Pure-Flexbox layout and box-model style definitions for `wayflex`.
//!
//! `wayflex` is intentionally **renderer-agnostic** and **100% Flexbox** (zero CSS Grid):
//! it owns layout geometry, box-model spacing, overflow/scroll clipping, and hit-testing,
//! while leaving visual rendering (Skia, OpenGL/GLES, Vulkan, wgpu, Cairo, terminal, etc.)
//! completely up to the host application or compositor.

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// Length, percentage, or automatic dimension for Flexbox sizing, spacing, and insets.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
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
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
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

    /// Creates symmetric horizontal (`left`/`right`) and vertical (`top`/`bottom`) edges.
    #[must_use]
    pub const fn xy(horizontal: T, vertical: T) -> Self {
        Self {
            top: vertical,
            right: horizontal,
            bottom: vertical,
            left: horizontal,
        }
    }
}

/// Flexbox main-axis direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum FlexDirection {
    #[default]
    Row,
    Column,
    RowReverse,
    ColumnReverse,
}

/// Flexbox line-wrapping policy.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum FlexWrap {
    #[default]
    NoWrap,
    Wrap,
    WrapReverse,
}

/// Main-axis item distribution (`justify-content`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum JustifyContent {
    Start,
    Center,
    End,
    SpaceBetween,
    SpaceAround,
    SpaceEvenly,
}

/// Multi-line cross-axis distribution (`align-content` for `flex-wrap` containers).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum AlignContent {
    Start,
    Center,
    End,
    Stretch,
    SpaceBetween,
    SpaceAround,
    SpaceEvenly,
}

/// Cross-axis item alignment (`align-items`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum AlignItems {
    Start,
    Center,
    End,
    Stretch,
}

/// Individual item cross-axis alignment override (`align-self`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum AlignSelf {
    Start,
    Center,
    End,
    Stretch,
}

/// Positioning scheme (`relative` or `absolute`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum PositionMode {
    #[default]
    Relative,
    Absolute,
}

/// Overflow clipping and scroll policy.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum OverflowMode {
    #[default]
    Visible,
    Hidden,
    ScrollY,
}

/// Complete pure-Flexbox layout and box-model style for a single node.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct FlexStyle {
    /// When `true`, maps to `display: none` (excluded from layout and hit-testing).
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
    pub aspect_ratio: Option<f32>,
    pub padding: Edges<f32>,
    pub margin: Edges<Dim>,
    /// Box-model border thicknesses accounted for by Flexbox sizing.
    pub border: Edges<f32>,

    // Positioning & overflow
    pub position: PositionMode,
    pub inset: Edges<Dim>,
    pub overflow: OverflowMode,
}

impl Default for FlexStyle {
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
            aspect_ratio: None,
            padding: Edges::all(0.0),
            margin: Edges::all(Dim::Px(0.0)),
            border: Edges::all(0.0),
            position: PositionMode::Relative,
            inset: Edges::all(Dim::Auto),
            overflow: OverflowMode::Visible,
        }
    }
}

impl FlexStyle {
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
            aspect_ratio: self.aspect_ratio,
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
                left: Dim::Px(self.border.left).to_taffy_lp(),
                right: Dim::Px(self.border.right).to_taffy_lp(),
                top: Dim::Px(self.border.top).to_taffy_lp(),
                bottom: Dim::Px(self.border.bottom).to_taffy_lp(),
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
