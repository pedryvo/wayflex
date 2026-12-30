//! Declarative pure-Flexbox UI node tree for `wayflex`.

use crate::style::{
    AlignItems, ColorRef, Dim, Edges, FlexDirection, FlexWrap, JustifyContent, NodeInteraction,
    StyleSet, SurfaceMaterial,
};
use crate::tw::{WayflexStyleError, apply_tw, apply_tw_strict};

/// Content payload carried by a [`Node`].
#[derive(Debug, Clone, PartialEq)]
pub enum NodeKind {
    /// Generic Flexbox container.
    Box,
    /// Single-line or truncated text label.
    Text(String),
    /// Inline SVG icon rendered at physical HiDPI resolution (`size_px` logical).
    SvgIcon { svg: String, size_px: f32 },
    /// Progress bar (`0.0..=1.0`).
    Progress { value: f32 },
    /// Flexible empty spacer (`flex-1`).
    Spacer,
}

/// Declarative Flexbox UI element.
#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    pub id: Option<String>,
    pub kind: NodeKind,
    pub styles: StyleSet,
    pub interaction: NodeInteraction,
    pub scroll_y: f32,
    pub children: Vec<Node>,
}

impl Node {
    /// Creates a new [`Node`] with the given [`NodeKind`].
    #[must_use]
    pub fn new(kind: NodeKind) -> Self {
        Self {
            id: None,
            kind,
            styles: StyleSet::default(),
            interaction: NodeInteraction::default(),
            scroll_y: 0.0,
            children: Vec::new(),
        }
    }

    /// Assigns an interactive identifier used by [`crate::hit::HitTree`].
    #[must_use]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Applies whitespace-separated Tailwind Flexbox utility classes.
    ///
    /// Unknown classes are ignored; for strict validation in tests use [`Node::try_tw`].
    #[must_use]
    pub fn tw(mut self, classes: &str) -> Self {
        apply_tw(&mut self.styles, classes);
        self
    }

    /// Strictly applies Tailwind Flexbox utility classes, returning an error for unknown or CSS Grid tokens.
    pub fn try_tw(mut self, classes: &str) -> Result<Self, WayflexStyleError> {
        apply_tw_strict(&mut self.styles, classes)?;
        Ok(self)
    }

    /// Sets hover interaction state (activates `hover:*` style overrides).
    #[must_use]
    pub fn hovered(mut self, hovered: bool) -> Self {
        self.interaction.hovered = hovered;
        self
    }

    /// Sets pressed/active interaction state (activates `active:*` style overrides).
    #[must_use]
    pub fn pressed(mut self, pressed: bool) -> Self {
        self.interaction.pressed = pressed;
        self
    }

    /// Sets selected interaction state (activates `selected:*` style overrides).
    #[must_use]
    pub fn selected(mut self, selected: bool) -> Self {
        self.interaction.selected = selected;
        self
    }

    /// Applies a full [`NodeInteraction`] struct.
    #[must_use]
    pub fn interaction(mut self, interaction: NodeInteraction) -> Self {
        self.interaction = interaction;
        self
    }

    /// Sets vertical scroll offset in logical pixels (for `overflow-y-auto` containers).
    #[must_use]
    pub fn scroll_y(mut self, offset: f32) -> Self {
        self.scroll_y = offset.max(0.0);
        self
    }

    /// Appends a single child node.
    #[must_use]
    pub fn child(mut self, child: Node) -> Self {
        self.children.push(child);
        self
    }

    /// Appends multiple child nodes.
    #[must_use]
    pub fn children<I>(mut self, children: I) -> Self
    where
        I: IntoIterator<Item = Node>,
    {
        self.children.extend(children);
        self
    }

    // --- Typed Flexbox & Visual Builder Shortcuts ---

    /// Sets `flex-direction: row`.
    #[must_use]
    pub fn flex_row(mut self) -> Self {
        self.styles.base.direction = FlexDirection::Row;
        self
    }

    /// Sets `flex-direction: column`.
    #[must_use]
    pub fn flex_col(mut self) -> Self {
        self.styles.base.direction = FlexDirection::Column;
        self
    }

    /// Enables `flex-wrap: wrap`.
    #[must_use]
    pub fn flex_wrap(mut self) -> Self {
        self.styles.base.wrap = FlexWrap::Wrap;
        self
    }

    /// Sets `flex: 1 1 0px`.
    #[must_use]
    pub fn flex_1(mut self) -> Self {
        self.styles.base.flex_grow = 1.0;
        self.styles.base.flex_shrink = 1.0;
        self.styles.base.flex_basis = Dim::Px(0.0);
        self
    }

    /// Sets uniform gap in logical pixels.
    #[must_use]
    pub fn gap(mut self, px: f32) -> Self {
        self.styles.base.gap_x = px;
        self.styles.base.gap_y = px;
        self
    }

    /// Sets uniform padding in logical pixels.
    #[must_use]
    pub fn p(mut self, px: f32) -> Self {
        self.styles.base.padding = Edges::all(px);
        self
    }

    /// Sets horizontal padding in logical pixels.
    #[must_use]
    pub fn px(mut self, px: f32) -> Self {
        self.styles.base.padding.left = px;
        self.styles.base.padding.right = px;
        self
    }

    /// Sets vertical padding in logical pixels.
    #[must_use]
    pub fn py(mut self, px: f32) -> Self {
        self.styles.base.padding.top = px;
        self.styles.base.padding.bottom = px;
        self
    }

    /// Sets main-axis justification.
    #[must_use]
    pub fn justify(mut self, j: JustifyContent) -> Self {
        self.styles.base.justify_content = Some(j);
        self
    }

    /// Sets cross-axis alignment.
    #[must_use]
    pub fn items(mut self, a: AlignItems) -> Self {
        self.styles.base.align_items = Some(a);
        self
    }

    /// Sets explicit width.
    #[must_use]
    pub fn w(mut self, dim: Dim) -> Self {
        self.styles.base.width = dim;
        self
    }

    /// Sets explicit height.
    #[must_use]
    pub fn h(mut self, dim: Dim) -> Self {
        self.styles.base.height = dim;
        self
    }

    /// Sets corner radius in logical pixels.
    #[must_use]
    pub fn rounded(mut self, px: f32) -> Self {
        self.styles.base.corner_radius = px.max(0.0);
        self
    }

    /// Sets background color reference.
    #[must_use]
    pub fn bg(mut self, color: ColorRef) -> Self {
        self.styles.base.background = Some(color);
        self
    }

    /// Sets surface material (`Glass`, `GlassDark`, `Bevel`, `AeroGradient`, `Solid`).
    #[must_use]
    pub fn material(mut self, mat: SurfaceMaterial) -> Self {
        self.styles.base.material = mat;
        self
    }

    /// Sets text color reference.
    #[must_use]
    pub fn text_color(mut self, color: ColorRef) -> Self {
        self.styles.base.text_color = Some(color);
        self
    }
}

/// Creates a generic Flexbox container (`flex-row` by default).
#[must_use]
pub fn div() -> Node {
    Node::new(NodeKind::Box)
}

/// Creates a horizontal Flexbox container (`flex-row`).
#[must_use]
pub fn row() -> Node {
    Node::new(NodeKind::Box).flex_row()
}

/// Creates a vertical Flexbox container (`flex-col`).
#[must_use]
pub fn col() -> Node {
    Node::new(NodeKind::Box).flex_col()
}

/// Creates a text leaf node.
#[must_use]
pub fn text(content: impl Into<String>) -> Node {
    Node::new(NodeKind::Text(content.into()))
}

/// Creates an interactive button box containing a centered text label.
#[must_use]
pub fn button(id: impl Into<String>, label: impl Into<String>) -> Node {
    row()
        .id(id)
        .tw("items-center justify-center px-3 py-1 rounded-md bevel border border-outline")
        .child(text(label).tw("truncate"))
}

/// Creates an SVG icon leaf node with explicit logical `size_px`.
#[must_use]
pub fn icon_svg(svg: impl Into<String>, size_px: f32) -> Node {
    let size = size_px.max(4.0);
    Node::new(NodeKind::SvgIcon {
        svg: svg.into(),
        size_px: size,
    })
    .w(Dim::Px(size))
    .h(Dim::Px(size))
}

/// Creates a progress bar leaf node (`value` clamped to `0.0..=1.0`).
#[must_use]
pub fn progress(value: f32) -> Node {
    Node::new(NodeKind::Progress {
        value: value.clamp(0.0, 1.0),
    })
    .tw("h-2 rounded-full")
}

/// Creates a flexible spacer (`flex-1`) that pushes sibling items apart.
#[must_use]
pub fn spacer() -> Node {
    Node::new(NodeKind::Spacer).flex_1()
}
