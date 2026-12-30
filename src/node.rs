//! Declarative, renderer-agnostic pure-Flexbox node tree (`Node<T>`).
//!
//! Each node carries a generic application payload `T` (defaulting to `()`), so
//! any Wayland compositor or GUI app can attach its own visual, paint, text, or
//! widget metadata while `wayflex` computes exact W3C Flexbox geometry and hitboxes.

use crate::style::{
    AlignContent, AlignItems, AlignSelf, Dim, Edges, FlexDirection, FlexStyle, FlexWrap,
    JustifyContent, OverflowMode, PositionMode,
};
use crate::tw::{WayflexStyleError, apply_tw, apply_tw_strict};

/// Declarative Flexbox layout node carrying optional user payload `T`.
#[derive(Debug, Clone, PartialEq)]
pub struct Node<T = ()> {
    pub id: Option<String>,
    pub style: FlexStyle,
    pub scroll_y: f32,
    pub data: T,
    pub children: Vec<Node<T>>,
}

impl<T: Default> Default for Node<T> {
    fn default() -> Self {
        Self::new(T::default())
    }
}

impl<T> Node<T> {
    /// Creates a new [`Node`] carrying custom payload `data`.
    #[must_use]
    pub fn new(data: T) -> Self {
        Self {
            id: None,
            style: FlexStyle::default(),
            scroll_y: 0.0,
            data,
            children: Vec::new(),
        }
    }

    /// Assigns an interactive identifier used by [`crate::hit::HitTree`] and lookup helpers.
    #[must_use]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Replaces the custom payload attached to this node.
    #[must_use]
    pub fn data(mut self, data: T) -> Self {
        self.data = data;
        self
    }

    /// Transforms this node's payload type while preserving layout structure.
    #[must_use]
    pub fn map_data<U>(self, f: &mut impl FnMut(T) -> U) -> Node<U> {
        let data = f(self.data);
        let children = self
            .children
            .into_iter()
            .map(|child| child.map_data(f))
            .collect();
        Node {
            id: self.id,
            style: self.style,
            scroll_y: self.scroll_y,
            data,
            children,
        }
    }

    /// Applies whitespace-separated Tailwind Flexbox utility classes.
    ///
    /// Non-layout tokens are ignored; for strict validation (including rejecting unknown
    /// classes and CSS Grid tokens), use [`Node::try_tw`].
    #[must_use]
    pub fn tw(mut self, classes: &str) -> Self {
        apply_tw(&mut self.style, classes);
        self
    }

    /// Strictly applies Tailwind Flexbox utility classes, returning an error on unknown
    /// or CSS Grid classes.
    pub fn try_tw(mut self, classes: &str) -> Result<Self, WayflexStyleError> {
        apply_tw_strict(&mut self.style, classes)?;
        Ok(self)
    }

    /// Replaces the node's [`FlexStyle`].
    #[must_use]
    pub fn style(mut self, style: FlexStyle) -> Self {
        self.style = style;
        self
    }

    /// Sets vertical scroll offset in logical pixels (active when `overflow-y-auto` is set).
    #[must_use]
    pub fn scroll_y(mut self, offset: f32) -> Self {
        self.scroll_y = offset.max(0.0);
        self
    }

    /// Appends a single child node.
    #[must_use]
    pub fn child(mut self, child: Node<T>) -> Self {
        self.children.push(child);
        self
    }

    /// Appends multiple child nodes.
    #[must_use]
    pub fn children<I>(mut self, children: I) -> Self
    where
        I: IntoIterator<Item = Node<T>>,
    {
        self.children.extend(children);
        self
    }

    // --- Typed Flexbox Builder Shortcuts ---

    /// Sets `flex-direction: row`.
    #[must_use]
    pub fn flex_row(mut self) -> Self {
        self.style.direction = FlexDirection::Row;
        self
    }

    /// Sets `flex-direction: column`.
    #[must_use]
    pub fn flex_col(mut self) -> Self {
        self.style.direction = FlexDirection::Column;
        self
    }

    /// Enables `flex-wrap: wrap`.
    #[must_use]
    pub fn flex_wrap(mut self) -> Self {
        self.style.wrap = FlexWrap::Wrap;
        self
    }

    /// Sets `flex: 1 1 0px`.
    #[must_use]
    pub fn flex_1(mut self) -> Self {
        self.style.flex_grow = 1.0;
        self.style.flex_shrink = 1.0;
        self.style.flex_basis = Dim::Px(0.0);
        self
    }

    /// Sets `flex-shrink: 0`.
    #[must_use]
    pub fn shrink_0(mut self) -> Self {
        self.style.flex_shrink = 0.0;
        self
    }

    /// Sets uniform gap in logical pixels.
    #[must_use]
    pub fn gap(mut self, px: f32) -> Self {
        self.style.gap_x = px;
        self.style.gap_y = px;
        self
    }

    /// Sets uniform padding in logical pixels.
    #[must_use]
    pub fn p(mut self, px: f32) -> Self {
        self.style.padding = Edges::all(px);
        self
    }

    /// Sets horizontal padding in logical pixels.
    #[must_use]
    pub fn px(mut self, px: f32) -> Self {
        self.style.padding.left = px;
        self.style.padding.right = px;
        self
    }

    /// Sets vertical padding in logical pixels.
    #[must_use]
    pub fn py(mut self, px: f32) -> Self {
        self.style.padding.top = px;
        self.style.padding.bottom = px;
        self
    }

    /// Sets main-axis justification.
    #[must_use]
    pub fn justify(mut self, j: JustifyContent) -> Self {
        self.style.justify_content = Some(j);
        self
    }

    /// Sets multi-line cross-axis distribution.
    #[must_use]
    pub fn align_content(mut self, ac: AlignContent) -> Self {
        self.style.align_content = Some(ac);
        self
    }

    /// Sets cross-axis alignment.
    #[must_use]
    pub fn items(mut self, a: AlignItems) -> Self {
        self.style.align_items = Some(a);
        self
    }

    /// Overrides cross-axis alignment on this item.
    #[must_use]
    pub fn align_self(mut self, a: AlignSelf) -> Self {
        self.style.align_self = Some(a);
        self
    }

    /// Sets explicit width.
    #[must_use]
    pub fn w(mut self, dim: Dim) -> Self {
        self.style.width = dim;
        self
    }

    /// Sets explicit height.
    #[must_use]
    pub fn h(mut self, dim: Dim) -> Self {
        self.style.height = dim;
        self
    }

    /// Sets positioning mode.
    #[must_use]
    pub fn position(mut self, mode: PositionMode) -> Self {
        self.style.position = mode;
        self
    }

    /// Sets overflow clipping / scroll policy.
    #[must_use]
    pub fn overflow(mut self, mode: OverflowMode) -> Self {
        self.style.overflow = mode;
        self
    }
}

/// Creates a generic Flexbox container (`flex-row` by default) with default payload `T::default()`.
#[must_use]
pub fn div<T: Default>() -> Node<T> {
    Node::new(T::default())
}

/// Creates a horizontal Flexbox container (`flex-row`) with default payload `T::default()`.
#[must_use]
pub fn row<T: Default>() -> Node<T> {
    Node::new(T::default()).flex_row()
}

/// Creates a vertical Flexbox container (`flex-col`) with default payload `T::default()`.
#[must_use]
pub fn col<T: Default>() -> Node<T> {
    Node::new(T::default()).flex_col()
}

/// Creates a leaf Flexbox node carrying custom payload `data`.
#[must_use]
pub fn leaf<T>(data: T) -> Node<T> {
    Node::new(data)
}

/// Creates a flexible empty spacer (`flex-1`) with default payload `T::default()`.
#[must_use]
pub fn spacer<T: Default>() -> Node<T> {
    Node::new(T::default()).flex_1()
}
