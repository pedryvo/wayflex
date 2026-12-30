//! Pure-Flexbox layout engine (`taffy` Flexbox-only) + pluggable [`Measurer`] + HiDPI geometry.

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use taffy::prelude as tp;

use crate::hit::HitTree;
use crate::node::Node;
use crate::style::{FlexStyle, OverflowMode};

/// Available space constraint forwarded to [`Measurer::measure`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AvailableSpace {
    /// Concrete maximum extent in logical pixels.
    Definite(f32),
    /// Intrinsic minimum content size query.
    MinContent,
    /// Intrinsic maximum content size query.
    MaxContent,
}

impl From<tp::AvailableSpace> for AvailableSpace {
    fn from(value: tp::AvailableSpace) -> Self {
        match value {
            tp::AvailableSpace::Definite(px) => Self::Definite(px),
            tp::AvailableSpace::MinContent => Self::MinContent,
            tp::AvailableSpace::MaxContent => Self::MaxContent,
        }
    }
}

/// Pluggable intrinsic size measurer for leaf nodes (e.g., text shaping via `cosmic-text`,
/// Pango, FreeType, images, or custom Wayland subsurfaces).
pub trait Measurer<T = ()> {
    /// Returns the intrinsic `(width, height)` in logical pixels for a leaf node carrying `data`.
    fn measure(
        &mut self,
        data: &T,
        known_width: Option<f32>,
        known_height: Option<f32>,
        available_width: AvailableSpace,
        available_height: AvailableSpace,
    ) -> (f32, f32);
}

/// Zero-overhead default measurer returning `(0, 0)` for leaves without explicit CSS dimensions.
#[derive(Debug, Default, Clone, Copy)]
pub struct NoopMeasurer;

impl<T> Measurer<T> for NoopMeasurer {
    fn measure(
        &mut self,
        _data: &T,
        known_width: Option<f32>,
        known_height: Option<f32>,
        _available_width: AvailableSpace,
        _available_height: AvailableSpace,
    ) -> (f32, f32) {
        (known_width.unwrap_or(0.0), known_height.unwrap_or(0.0))
    }
}

/// Axis-aligned rectangle in logical pixels relative to the viewport top-left `(0, 0)`.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct LayoutRect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

/// Edge-snapped physical pixel rectangle for fractional HiDPI (`1.25×`, `1.5×`, `2.0×`) buffers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct PhysicalRect {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

impl LayoutRect {
    /// Creates a new [`LayoutRect`].
    #[must_use]
    pub const fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    /// Right edge (`x + width`).
    #[must_use]
    pub fn right(&self) -> f32 {
        self.x + self.width
    }

    /// Bottom edge (`y + height`).
    #[must_use]
    pub fn bottom(&self) -> f32 {
        self.y + self.height
    }

    /// Returns `true` if logical point `(px, py)` falls inside `[x, x+width) × [y, y+height)`.
    #[must_use]
    pub fn contains(&self, px: f32, py: f32) -> bool {
        px >= self.x && py >= self.y && px < self.x + self.width && py < self.y + self.height
    }

    /// Returns the intersection of two rectangles, or `None` if disjoint.
    #[must_use]
    pub fn intersect(&self, other: &Self) -> Option<Self> {
        let left = self.x.max(other.x);
        let top = self.y.max(other.y);
        let right = self.right().min(other.right());
        let bottom = self.bottom().min(other.bottom());
        if right > left && bottom > top {
            Some(Self::new(left, top, right - left, bottom - top))
        } else {
            None
        }
    }

    /// Converts this logical rectangle to an edge-snapped [`PhysicalRect`] at `scale_factor`.
    ///
    /// Snapping both `x0`/`x1` and `y0`/`y1` prevents 1px hairline seams between adjacent
    /// sibling panes under fractional scaling (`1.25×`, `1.5×`, `1.75×`).
    #[must_use]
    pub fn to_physical(&self, scale_factor: f32) -> PhysicalRect {
        let s = sanitize_scale(scale_factor);
        let x0 = (self.x * s).round() as i32;
        let y0 = (self.y * s).round() as i32;
        let x1 = ((self.x + self.width) * s).round() as i32;
        let y1 = ((self.y + self.height) * s).round() as i32;
        PhysicalRect {
            x: x0,
            y: y0,
            width: (x1 - x0).max(0) as u32,
            height: (y1 - y0).max(0) as u32,
        }
    }
}

/// Laid-out Flexbox node with absolute logical coordinates, content box, clip rect, and payload `T`.
#[derive(Debug, Clone, PartialEq)]
pub struct ComputedNode<T = ()> {
    pub id: Option<String>,
    pub style: FlexStyle,
    /// Outer border-box rectangle in viewport-relative logical pixels.
    pub rect: LayoutRect,
    /// Inner content-box rectangle (excluding border and padding).
    pub content_rect: LayoutRect,
    /// Active ancestor clip rectangle (`overflow-hidden` / `overflow-y-auto`), if any.
    pub clip_rect: Option<LayoutRect>,
    pub scroll_y: f32,
    pub data: T,
    pub children: Vec<ComputedNode<T>>,
}

impl<T> ComputedNode<T> {
    /// Recursively finds the first laid-out node matching `target_id`.
    #[must_use]
    pub fn find_by_id(&self, target_id: &str) -> Option<&Self> {
        if self.id.as_deref() == Some(target_id) {
            return Some(self);
        }
        for child in &self.children {
            if let Some(found) = child.find_by_id(target_id) {
                return Some(found);
            }
        }
        None
    }

    /// Walks the computed tree in front-to-back paint order (parent before children).
    pub fn visit(&self, f: &mut impl FnMut(&Self)) {
        f(self);
        for child in &self.children {
            child.visit(f);
        }
    }
}

/// Complete pure-Flexbox layout result for a viewport at a given HiDPI `scale_factor`.
#[derive(Debug, Clone, PartialEq)]
pub struct ComputedLayout<T = ()> {
    pub root: ComputedNode<T>,
    pub viewport_width: f32,
    pub viewport_height: f32,
    pub scale_factor: f32,
}

impl<T> ComputedLayout<T> {
    /// Builds a front-to-back [`HitTree`] from this layout for pointer hit-testing.
    #[must_use]
    pub fn hit_tree(&self) -> HitTree {
        HitTree::from_layout(self)
    }

    /// Finds a laid-out node by its `.id(...)`.
    #[must_use]
    pub fn find_by_id(&self, target_id: &str) -> Option<&ComputedNode<T>> {
        self.root.find_by_id(target_id)
    }

    /// Returns the physical pixel buffer dimensions `(width, height)` for this viewport and scale.
    #[must_use]
    pub fn physical_size(&self) -> (u32, u32) {
        let s = sanitize_scale(self.scale_factor);
        (
            (self.viewport_width * s).round().max(1.0) as u32,
            (self.viewport_height * s).round().max(1.0) as u32,
        )
    }

    /// Returns the snapped physical pixel rectangle of a laid-out node.
    #[must_use]
    pub fn physical_rect(&self, rect: LayoutRect) -> PhysicalRect {
        rect.to_physical(self.scale_factor)
    }
}

/// Computes pure-Flexbox layout for `root` inside `viewport_width × viewport_height` logical pixels
/// using [`NoopMeasurer`].
#[must_use]
pub fn compute_layout<T: Clone>(
    root: &Node<T>,
    viewport_width: f32,
    viewport_height: f32,
    scale_factor: f32,
) -> ComputedLayout<T> {
    let mut noop = NoopMeasurer;
    compute_layout_with_measurer(
        root,
        viewport_width,
        viewport_height,
        scale_factor,
        &mut noop,
    )
}

/// Computes pure-Flexbox layout for `root` with a custom [`Measurer`] for intrinsic leaf sizing.
#[must_use]
pub fn compute_layout_with_measurer<T: Clone, M: Measurer<T>>(
    root: &Node<T>,
    viewport_width: f32,
    viewport_height: f32,
    scale_factor: f32,
    measurer: &mut M,
) -> ComputedLayout<T> {
    let vw = viewport_width.max(1.0);
    let vh = viewport_height.max(1.0);
    let scale = sanitize_scale(scale_factor);

    let mut taffy: taffy::TaffyTree<usize> = taffy::TaffyTree::new();
    let mut metas = Vec::new();
    let root_id = build_taffy_subtree(&mut taffy, root, &mut metas);

    let available = tp::Size {
        width: tp::AvailableSpace::Definite(vw),
        height: tp::AvailableSpace::Definite(vh),
    };

    let _ = taffy.compute_layout_with_measure(
        root_id,
        available,
        |inputs, _node_id, node_context, style| {
            taffy::compute_leaf_layout(
                inputs,
                style,
                |_, _| 0.0,
                |known_dimensions, available_space| {
                    if let (Some(w), Some(h)) = (known_dimensions.width, known_dimensions.height) {
                        return tp::Size {
                            width: w,
                            height: h,
                        };
                    }
                    if let Some(&meta_idx) = node_context.as_deref() {
                        let (w, h) = measurer.measure(
                            &metas[meta_idx].data,
                            known_dimensions.width,
                            known_dimensions.height,
                            available_space.width.into(),
                            available_space.height.into(),
                        );
                        tp::Size {
                            width: known_dimensions.width.unwrap_or(w.max(0.0)),
                            height: known_dimensions.height.unwrap_or(h.max(0.0)),
                        }
                    } else {
                        tp::Size {
                            width: known_dimensions.width.unwrap_or(0.0),
                            height: known_dimensions.height.unwrap_or(0.0),
                        }
                    }
                },
            )
        },
    );

    let mut cursor = 0usize;
    let computed_root = extract_computed(&taffy, root_id, &metas, &mut cursor, 0.0, 0.0, None);

    ComputedLayout {
        root: computed_root,
        viewport_width: vw,
        viewport_height: vh,
        scale_factor: scale,
    }
}

struct NodeMeta<T> {
    id: Option<String>,
    style: FlexStyle,
    scroll_y: f32,
    data: T,
    taffy_children: Vec<taffy::NodeId>,
}

fn build_taffy_subtree<T: Clone>(
    taffy: &mut taffy::TaffyTree<usize>,
    node: &Node<T>,
    metas: &mut Vec<NodeMeta<T>>,
) -> taffy::NodeId {
    let taffy_style = node.style.to_taffy();
    let meta_idx = metas.len();
    metas.push(NodeMeta {
        id: node.id.clone(),
        style: node.style.clone(),
        scroll_y: node.scroll_y,
        data: node.data.clone(),
        taffy_children: Vec::new(),
    });

    if node.children.is_empty() {
        taffy
            .new_leaf_with_context(taffy_style, meta_idx)
            .expect("taffy leaf")
    } else {
        let child_ids: Vec<taffy::NodeId> = node
            .children
            .iter()
            .map(|c| build_taffy_subtree(taffy, c, metas))
            .collect();
        metas[meta_idx].taffy_children = child_ids.clone();
        taffy
            .new_with_children(taffy_style, &child_ids)
            .expect("taffy container")
    }
}

fn extract_computed<T: Clone>(
    taffy: &taffy::TaffyTree<usize>,
    node_id: taffy::NodeId,
    metas: &[NodeMeta<T>],
    cursor: &mut usize,
    origin_x: f32,
    origin_y: f32,
    inherited_clip: Option<LayoutRect>,
) -> ComputedNode<T> {
    let meta = &metas[*cursor];
    *cursor += 1;

    let layout = taffy.layout(node_id).expect("computed taffy layout");
    let rect = LayoutRect::new(
        origin_x + layout.location.x,
        origin_y + layout.location.y,
        layout.size.width,
        layout.size.height,
    );

    let inset_left = layout.border.left + layout.padding.left;
    let inset_top = layout.border.top + layout.padding.top;
    let inset_right = layout.border.right + layout.padding.right;
    let inset_bottom = layout.border.bottom + layout.padding.bottom;
    let content_rect = LayoutRect::new(
        rect.x + inset_left,
        rect.y + inset_top,
        (rect.width - inset_left - inset_right).max(0.0),
        (rect.height - inset_top - inset_bottom).max(0.0),
    );

    let child_clip = match meta.style.overflow {
        OverflowMode::Hidden | OverflowMode::ScrollY => match inherited_clip {
            Some(parent_clip) => parent_clip.intersect(&rect).or(Some(LayoutRect::default())),
            None => Some(rect),
        },
        OverflowMode::Visible => inherited_clip,
    };

    let child_origin_y = if meta.style.overflow == OverflowMode::ScrollY {
        rect.y - meta.scroll_y
    } else {
        rect.y
    };

    let mut children = Vec::with_capacity(meta.taffy_children.len());
    for &child_id in &meta.taffy_children {
        children.push(extract_computed(
            taffy,
            child_id,
            metas,
            cursor,
            rect.x,
            child_origin_y,
            child_clip,
        ));
    }

    ComputedNode {
        id: meta.id.clone(),
        style: meta.style.clone(),
        rect,
        content_rect,
        clip_rect: inherited_clip,
        scroll_y: meta.scroll_y,
        data: meta.data.clone(),
        children,
    }
}

pub(crate) fn sanitize_scale(scale: f32) -> f32 {
    if scale.is_finite() && scale > 0.0 {
        scale
    } else {
        1.0
    }
}
