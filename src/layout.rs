//! Pure-Flexbox layout computation via `taffy` + HiDPI geometry resolution.

use taffy::prelude as tp;

use crate::hit::HitTree;
use crate::node::{Node, NodeKind};
use crate::style::{OverflowMode, WayflexStyle};

/// Axis-aligned rectangle in logical pixels relative to the viewport top-left `(0, 0)`.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct LayoutRect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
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
        let right = (self.x + self.width).min(other.x + other.width);
        let bottom = (self.y + self.height).min(other.y + other.height);
        if right > left && bottom > top {
            Some(Self::new(left, top, right - left, bottom - top))
        } else {
            None
        }
    }

    /// Scales this logical rectangle into snapped integer physical pixel coordinates `(x, y, w, h)`.
    #[must_use]
    pub fn to_physical_i32(&self, scale_factor: f32) -> (i32, i32, u32, u32) {
        let s = sanitize_scale(scale_factor);
        let x0 = (self.x * s).round() as i32;
        let y0 = (self.y * s).round() as i32;
        let x1 = ((self.x + self.width) * s).round() as i32;
        let y1 = ((self.y + self.height) * s).round() as i32;
        (x0, y0, (x1 - x0).max(0) as u32, (y1 - y0).max(0) as u32)
    }
}

/// Laid-out node with absolute logical coordinates, resolved style, and active clip rectangle.
#[derive(Debug, Clone, PartialEq)]
pub struct ComputedNode {
    pub id: Option<String>,
    pub kind: NodeKind,
    pub style: WayflexStyle,
    pub rect: LayoutRect,
    pub clip_rect: Option<LayoutRect>,
    pub scroll_y: f32,
    pub children: Vec<ComputedNode>,
}

impl ComputedNode {
    /// Recursively searches for a laid-out node matching `target_id`.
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
}

/// Complete Flexbox layout result for a viewport at a given `scale_factor`.
#[derive(Debug, Clone, PartialEq)]
pub struct ComputedLayout {
    pub root: ComputedNode,
    pub viewport_width: f32,
    pub viewport_height: f32,
    pub scale_factor: f32,
}

impl ComputedLayout {
    /// Builds a front-to-back [`HitTree`] from this layout for pointer hit-testing.
    #[must_use]
    pub fn hit_tree(&self) -> HitTree {
        HitTree::from_layout(self)
    }

    /// Finds a laid-out node by its `.id(...)`.
    #[must_use]
    pub fn find_by_id(&self, target_id: &str) -> Option<&ComputedNode> {
        self.root.find_by_id(target_id)
    }

    /// Returns the physical pixel buffer dimensions `(width, height)` for this viewport & scale.
    #[must_use]
    pub fn physical_size(&self) -> (u32, u32) {
        let s = sanitize_scale(self.scale_factor);
        (
            (self.viewport_width * s).round().max(1.0) as u32,
            (self.viewport_height * s).round().max(1.0) as u32,
        )
    }
}

enum MeasureContext {
    Text {
        content: String,
        font_size: f32,
        bold: bool,
        mono: bool,
        truncate: bool,
    },
    SvgIcon {
        size_px: f32,
    },
}

/// Computes pure-Flexbox layout for `root` inside `viewport_width × viewport_height` logical pixels.
#[must_use]
pub fn compute_layout(
    root: &Node,
    viewport_width: f32,
    viewport_height: f32,
    scale_factor: f32,
) -> ComputedLayout {
    compute_layout_with_fonts(
        root,
        viewport_width,
        viewport_height,
        scale_factor,
        "Noto Sans",
        "JetBrains Mono",
    )
}

/// Computes pure-Flexbox layout using explicit UI and monospace font family names for text measurement.
#[must_use]
pub fn compute_layout_with_fonts(
    root: &Node,
    viewport_width: f32,
    viewport_height: f32,
    scale_factor: f32,
    font_ui: &str,
    font_mono: &str,
) -> ComputedLayout {
    let vw = viewport_width.max(1.0);
    let vh = viewport_height.max(1.0);
    let scale = sanitize_scale(scale_factor);

    let mut taffy: taffy::TaffyTree<MeasureContext> = taffy::TaffyTree::new();
    let mut resolved_tree = Vec::new();
    let root_id = build_taffy_subtree(&mut taffy, root, None, &mut resolved_tree);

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
                    measure_leaf(
                        known_dimensions,
                        available_space,
                        node_context,
                        font_ui,
                        font_mono,
                    )
                },
            )
        },
    );

    let mut cursor = 0usize;
    let computed_root =
        extract_computed(&taffy, root_id, &resolved_tree, &mut cursor, 0.0, 0.0, None);

    ComputedLayout {
        root: computed_root,
        viewport_width: vw,
        viewport_height: vh,
        scale_factor: scale,
    }
}

struct ResolvedNodeMeta {
    id: Option<String>,
    kind: NodeKind,
    style: WayflexStyle,
    scroll_y: f32,
    taffy_children: Vec<taffy::NodeId>,
}

fn build_taffy_subtree(
    taffy: &mut taffy::TaffyTree<MeasureContext>,
    node: &Node,
    parent_style: Option<&WayflexStyle>,
    metas: &mut Vec<ResolvedNodeMeta>,
) -> taffy::NodeId {
    let mut resolved_style = node.styles.resolve(node.interaction);
    if let Some(parent) = parent_style {
        resolved_style.inherit_typography_from(parent);
    }
    let taffy_style = resolved_style.to_taffy();

    let meta_idx = metas.len();
    metas.push(ResolvedNodeMeta {
        id: node.id.clone(),
        kind: node.kind.clone(),
        style: resolved_style.clone(),
        scroll_y: node.scroll_y,
        taffy_children: Vec::new(),
    });

    if node.children.is_empty() {
        match &node.kind {
            NodeKind::Text(content) => taffy
                .new_leaf_with_context(
                    taffy_style,
                    MeasureContext::Text {
                        content: content.clone(),
                        font_size: resolved_style.effective_font_size(),
                        bold: resolved_style.effective_font_bold(),
                        mono: resolved_style.effective_font_mono(),
                        truncate: resolved_style.truncate,
                    },
                )
                .expect("taffy leaf text"),
            NodeKind::SvgIcon { size_px, .. } => taffy
                .new_leaf_with_context(taffy_style, MeasureContext::SvgIcon { size_px: *size_px })
                .expect("taffy leaf icon"),
            NodeKind::Box | NodeKind::Progress { .. } | NodeKind::Spacer => {
                taffy.new_leaf(taffy_style).expect("taffy leaf")
            }
        }
    } else {
        let child_ids: Vec<taffy::NodeId> = node
            .children
            .iter()
            .map(|c| build_taffy_subtree(taffy, c, Some(&resolved_style), metas))
            .collect();
        metas[meta_idx].taffy_children = child_ids.clone();
        taffy
            .new_with_children(taffy_style, &child_ids)
            .expect("taffy container")
    }
}

fn measure_leaf(
    known_dimensions: tp::Size<Option<f32>>,
    available_space: tp::Size<tp::AvailableSpace>,
    context: Option<&mut MeasureContext>,
    font_ui: &str,
    font_mono: &str,
) -> tp::Size<f32> {
    if let (Some(w), Some(h)) = (known_dimensions.width, known_dimensions.height) {
        return tp::Size {
            width: w,
            height: h,
        };
    }

    match context {
        Some(MeasureContext::SvgIcon { size_px }) => tp::Size {
            width: known_dimensions.width.unwrap_or(*size_px),
            height: known_dimensions.height.unwrap_or(*size_px),
        },
        Some(MeasureContext::Text {
            content,
            font_size,
            bold,
            mono,
            truncate,
        }) => {
            let line_h = (*font_size * 1.36).ceil();
            let natural_w = measure_text_natural_width(
                content,
                *font_size,
                line_h,
                *bold,
                if *mono { font_mono } else { font_ui },
                *mono,
            );

            let width = match known_dimensions.width {
                Some(w) => w,
                None => match available_space.width {
                    tp::AvailableSpace::Definite(max_w) => natural_w.min(max_w),
                    tp::AvailableSpace::MinContent => {
                        if *truncate {
                            0.0
                        } else {
                            natural_w
                        }
                    }
                    tp::AvailableSpace::MaxContent => natural_w,
                },
            };
            let height = known_dimensions.height.unwrap_or(line_h);
            tp::Size { width, height }
        }
        None => tp::Size {
            width: known_dimensions.width.unwrap_or(0.0),
            height: known_dimensions.height.unwrap_or(0.0),
        },
    }
}

#[cfg(feature = "skia")]
fn measure_text_natural_width(
    content: &str,
    font_size: f32,
    line_h: f32,
    bold: bool,
    family_name: &str,
    _mono: bool,
) -> f32 {
    use std::sync::{Mutex, OnceLock};

    use cosmic_text::{Attrs, Buffer, Family, FontSystem, Metrics, Shaping, Weight, Wrap};

    if content.is_empty() {
        return 0.0;
    }

    static FONT_SYS: OnceLock<Mutex<FontSystem>> = OnceLock::new();
    let mutex = FONT_SYS.get_or_init(|| Mutex::new(FontSystem::new()));
    let Ok(mut font_system) = mutex.lock() else {
        return (content.chars().count() as f32 * font_size * 0.68).ceil() + 2.0;
    };

    let metrics = Metrics::new(font_size.max(6.0), line_h.max(8.0));
    let mut buf = Buffer::new(&mut font_system, metrics);
    buf.set_wrap(&mut font_system, Wrap::None);
    buf.set_size(&mut font_system, Some(100_000.0), Some(line_h * 2.0));
    let mut attrs = Attrs::new().family(Family::Name(family_name));
    if bold {
        attrs = attrs.weight(Weight::BOLD);
    }
    buf.set_text(&mut font_system, content, attrs, Shaping::Advanced);
    buf.shape_until_scroll(&mut font_system, false);
    let measured = buf.layout_runs().next().map(|r| r.line_w).unwrap_or(0.0);
    // Add 2 logical px safety margin for fractional HiDPI glyph hinting and rounding.
    (measured + 2.0).ceil()
}

#[cfg(not(feature = "skia"))]
fn measure_text_natural_width(
    content: &str,
    font_size: f32,
    _line_h: f32,
    bold: bool,
    _family_name: &str,
    mono: bool,
) -> f32 {
    if content.is_empty() {
        return 0.0;
    }
    let ratio = if mono {
        0.66
    } else if bold {
        0.70
    } else {
        0.64
    };
    (content.chars().count() as f32 * font_size * ratio).ceil() + 2.0
}

fn extract_computed(
    taffy: &taffy::TaffyTree<MeasureContext>,
    node_id: taffy::NodeId,
    metas: &[ResolvedNodeMeta],
    cursor: &mut usize,
    origin_x: f32,
    origin_y: f32,
    inherited_clip: Option<LayoutRect>,
) -> ComputedNode {
    let meta = &metas[*cursor];
    *cursor += 1;

    let layout = taffy.layout(node_id).expect("computed taffy layout");
    let rect = LayoutRect::new(
        origin_x + layout.location.x,
        origin_y + layout.location.y,
        layout.size.width,
        layout.size.height,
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
        kind: meta.kind.clone(),
        style: meta.style.clone(),
        rect,
        clip_rect: inherited_clip,
        scroll_y: meta.scroll_y,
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
